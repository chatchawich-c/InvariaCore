use crate::tape::{AdamState, Tape};

#[derive(Clone, Debug)]
pub struct DimInvariantNet {
    pub n_features: usize,
    pub n_invariants: usize,
    pub exponents: Vec<f64>,
    pub weights: Vec<f64>,
    pub bias: f64,
    pub threshold: f64,
}

impl DimInvariantNet {
    pub fn new(n_features: usize, n_invariants: usize) -> Self {
        let mut exponents = vec![0.0; n_invariants * n_features];
        for k in 0..n_invariants {
            if n_features > 0 {
                exponents[k * n_features + (k % n_features)] = 1.0;
                if n_features > 1 {
                    exponents[k * n_features + ((k + 1) % n_features)] = -1.0;
                }
            }
        }
        let weights = vec![0.5; n_invariants];
        Self {
            n_features,
            n_invariants,
            exponents,
            weights,
            bias: 0.0,
            threshold: 0.5,
        }
    }

    fn all_params(&self) -> Vec<f64> {
        let mut p = self.exponents.clone();
        p.extend_from_slice(&self.weights);
        p.push(self.bias);
        p
    }

    fn set_params(&mut self, p: &[f64]) {
        let exp_len = self.n_invariants * self.n_features;
        self.exponents.copy_from_slice(&p[..exp_len]);
        self.weights
            .copy_from_slice(&p[exp_len..exp_len + self.n_invariants]);
        self.bias = p[exp_len + self.n_invariants];
    }

    fn forward_tape(&self, tape: &mut Tape, p_ids: &[usize], x: &[f64]) -> usize {
        let exp_len = self.n_invariants * self.n_features;
        let mut out = p_ids[exp_len + self.n_invariants];
        for k in 0..self.n_invariants {
            let mut log_pi = tape.leaf(0.0);
            for j in 0..self.n_features.min(x.len()) {
                let lx = tape.leaf((x[j].abs() + 1e-6).ln());
                let term = tape.mul(p_ids[k * self.n_features + j], lx);
                log_pi = tape.add(log_pi, term);
            }
            let pi_act = tape.tanh(log_pi);
            let w_term = tape.mul(p_ids[exp_len + k], pi_act);
            out = tape.add(out, w_term);
        }
        out
    }

    pub fn residual(&self, x: &[f64]) -> f64 {
        let mut out = self.bias;
        for k in 0..self.n_invariants {
            let mut log_pi = 0.0;
            for j in 0..self.n_features.min(x.len()) {
                log_pi += self.exponents[k * self.n_features + j] * (x[j].abs() + 1e-6).ln();
            }
            out += self.weights[k] * log_pi.tanh();
        }
        out.abs()
    }

    pub fn fit(&mut self, samples: &[Vec<f64>], epochs: usize, lr: f64, adversarial_game: bool) {
        if samples.is_empty() || self.n_features == 0 {
            return;
        }
        let mut params = self.all_params();
        let mut opt = AdamState::new(params.len());
        let mut grads = vec![0.0; params.len()];
        let exp_len = self.n_invariants * self.n_features;
        for _ in 0..epochs {
            grads.fill(0.0);
            for x in samples {
                let mut tape = Tape::new();
                let p_ids: Vec<usize> = params.iter().map(|&v| tape.leaf(v)).collect();
                let pred = self.forward_tape(&mut tape, &p_ids, x);
                let mut loss = tape.sq(pred);
                for k in 0..self.n_invariants {
                    let mut norm_sq = tape.leaf(0.0);
                    for j in 0..self.n_features {
                        let s = tape.sq(p_ids[k * self.n_features + j]);
                        norm_sq = tape.add(norm_sq, s);
                    }
                    let one = tape.leaf(1.0);
                    let diff = tape.sub(norm_sq, one);
                    let pen = tape.sq(diff);
                    let w_pen = tape.scale(pen, 0.05);
                    loss = tape.add(loss, w_pen);
                }
                if adversarial_game {
                    let x_scaled: Vec<f64> = x.iter().map(|&v| v * 1.5).collect();
                    let pred_s = self.forward_tape(&mut tape, &p_ids, &x_scaled);
                    let inv_pen = tape.sq(pred_s);
                    let w_inv = tape.scale(inv_pen, 0.5);
                    loss = tape.add(loss, w_inv);
                    let mut x_atk = x.clone();
                    x_atk[0] *= 5.0;
                    let pred_a = self.forward_tape(&mut tape, &p_ids, &x_atk);
                    let a_sq = tape.sq(pred_a);
                    let margin = tape.leaf(0.25);
                    let gap = tape.sub(margin, a_sq);
                    let hinge = tape.relu(gap);
                    let w_h = tape.scale(hinge, 0.2);
                    loss = tape.add(loss, w_h);
                }
                let _ = exp_len;
                let g = tape.backward(loss);
                for (i, &pid) in p_ids.iter().enumerate() {
                    grads[i] += g[pid] / (samples.len() as f64);
                }
            }
            opt.step(&mut params, &grads, lr);
            self.set_params(&params);
        }
        let mut res: Vec<f64> = samples.iter().map(|x| self.residual(x)).collect();
        res.sort_by(|a, b| a.total_cmp(b));
        let p99 = ((res.len() as f64) * 0.99) as usize;
        self.threshold = res[p99.min(res.len() - 1)].max(1e-4) * 1.5;
    }
}
