use crate::tape::{AdamState, Tape};

#[derive(Clone, Debug)]
pub struct SpectralObserverNet {
    pub omega: f64,
    pub zeta: f64,
    pub gain: f64,
    pub threshold: f64,
}

impl SpectralObserverNet {
    pub fn new(omega: f64, zeta: f64) -> Self {
        Self {
            omega,
            zeta,
            gain: 0.25,
            threshold: 0.5,
        }
    }

    fn track_tape(&self, tape: &mut Tape, p_ids: &[usize], seq: &[f64]) -> usize {
        let mut u = tape.leaf(seq.first().copied().unwrap_or(0.0));
        let mut v = tape.leaf(0.0);
        let mut total_err = tape.leaf(0.0);
        let om2 = tape.sq(p_ids[0]);
        let two_z = tape.scale(p_ids[1], 2.0);
        let damp = tape.mul(two_z, p_ids[0]);
        for &obs in seq {
            let y = tape.leaf(obs);
            let inn = tape.sub(y, u);
            let err_sq = tape.sq(inn);
            total_err = tape.add(total_err, err_sq);
            let d_term = tape.mul(damp, v);
            let k_term = tape.mul(om2, u);
            let g_term = tape.mul(p_ids[2], inn);
            let v1 = tape.sub(v, d_term);
            let v2 = tape.sub(v1, k_term);
            v = tape.add(v2, g_term);
            u = tape.add(u, v);
        }
        tape.scale(total_err, 1.0 / (seq.len().max(1) as f64))
    }

    pub fn innovation_energy(&self, seq: &[f64]) -> f64 {
        let mut u = seq.first().copied().unwrap_or(0.0);
        let mut v = 0.0;
        let mut sum = 0.0;
        for &obs in seq {
            let inn = obs - u;
            sum += inn * inn;
            v = v - 2.0 * self.zeta * self.omega * v - self.omega * self.omega * u
                + self.gain * inn;
            u += v;
        }
        sum / (seq.len().max(1) as f64)
    }

    pub fn fit(&mut self, sequences: &[Vec<f64>], epochs: usize, lr: f64, adversarial_game: bool) {
        if sequences.is_empty() {
            return;
        }
        let mut params = vec![self.omega, self.zeta, self.gain];
        let mut opt = AdamState::new(3);
        let mut grads = vec![0.0; 3];
        for _ in 0..epochs {
            grads.fill(0.0);
            for seq in sequences {
                let mut tape = Tape::new();
                let p_ids: Vec<usize> = params.iter().map(|&v| tape.leaf(v)).collect();
                let mut loss = self.track_tape(&mut tape, &p_ids, seq);
                if adversarial_game {
                    let atk: Vec<f64> = seq
                        .iter()
                        .enumerate()
                        .map(|(t, &v)| v + 0.8 * ((t as f64) * params[0]).sin())
                        .collect();
                    let atk_e = self.track_tape(&mut tape, &p_ids, &atk);
                    let margin = tape.leaf(0.3);
                    let gap = tape.sub(margin, atk_e);
                    let hinge = tape.relu(gap);
                    let w_h = tape.scale(hinge, 0.2);
                    loss = tape.add(loss, w_h);
                }
                let g = tape.backward(loss);
                for (i, &pid) in p_ids.iter().enumerate() {
                    grads[i] += g[pid] / (sequences.len() as f64);
                }
            }
            opt.step(&mut params, &grads, lr);
            params[0] = params[0].clamp(0.01, 1.5);
            params[1] = params[1].clamp(0.01, 1.0);
            params[2] = params[2].clamp(0.01, 0.9);
            self.omega = params[0];
            self.zeta = params[1];
            self.gain = params[2];
        }
        let mut scores: Vec<f64> = sequences
            .iter()
            .map(|s| self.innovation_energy(s))
            .collect();
        scores.sort_by(|a, b| a.total_cmp(b));
        let p99 = ((scores.len() as f64) * 0.99) as usize;
        self.threshold = scores[p99.min(scores.len() - 1)].max(1e-4) * 1.5;
    }
}
