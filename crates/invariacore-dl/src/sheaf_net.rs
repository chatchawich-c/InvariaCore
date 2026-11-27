use crate::tape::{AdamState, Tape};

#[derive(Clone, Debug)]
pub struct SheafGuard {
    pub edges: Vec<(usize, usize)>,
    pub params: Vec<f64>,
    pub threshold: f64,
}

impl SheafGuard {
    pub fn new(edges: Vec<(usize, usize)>) -> Self {
        let params = vec![1.0; edges.len() * 2];
        Self {
            edges,
            params,
            threshold: 0.5,
        }
    }

    fn forward_tape(&self, tape: &mut Tape, p_ids: &[usize], x: &[f64]) -> usize {
        let mut total = tape.leaf(0.0);
        for (idx, &(u, v)) in self.edges.iter().enumerate() {
            if u < x.len() && v < x.len() {
                let xu = tape.leaf(x[u]);
                let xv = tape.leaf(x[v]);
                let lu = tape.mul(p_ids[2 * idx], xu);
                let lv = tape.mul(p_ids[2 * idx + 1], xv);
                let diff = tape.sub(lu, lv);
                let e = tape.sq(diff);
                total = tape.add(total, e);
            }
        }
        total
    }

    pub fn energy(&self, x: &[f64]) -> f64 {
        let mut sum = 0.0;
        for (idx, &(u, v)) in self.edges.iter().enumerate() {
            if u < x.len() && v < x.len() {
                let diff = self.params[2 * idx] * x[u] - self.params[2 * idx + 1] * x[v];
                sum += diff * diff;
            }
        }
        sum
    }

    pub fn fit(&mut self, samples: &[Vec<f64>], epochs: usize, lr: f64, adversarial_game: bool) {
        if samples.is_empty() || self.edges.is_empty() {
            return;
        }
        let mut opt = AdamState::new(self.params.len());
        let mut grads = vec![0.0; self.params.len()];
        for _ in 0..epochs {
            grads.fill(0.0);
            for x in samples {
                let mut tape = Tape::new();
                let p_ids: Vec<usize> = self.params.iter().map(|&v| tape.leaf(v)).collect();
                let clean_e = self.forward_tape(&mut tape, &p_ids, x);
                let mut anchor = tape.leaf(0.0);
                for &pid in &p_ids {
                    let one = tape.leaf(1.0);
                    let d = tape.sub(pid, one);
                    let sq = tape.sq(d);
                    anchor = tape.add(anchor, sq);
                }
                let reg = tape.scale(anchor, 0.05);
                let mut loss = tape.add(clean_e, reg);
                if adversarial_game && !x.is_empty() {
                    let mut x_adv = x.clone();
                    let target = (self.edges[0].1).min(x.len() - 1);
                    x_adv[target] += 2.5;
                    let adv_e = self.forward_tape(&mut tape, &p_ids, &x_adv);
                    let margin = tape.leaf(4.0);
                    let gap = tape.sub(margin, adv_e);
                    let hinge = tape.relu(gap);
                    let w_hinge = tape.scale(hinge, 0.25);
                    loss = tape.add(loss, w_hinge);
                }
                let g = tape.backward(loss);
                for (i, &pid) in p_ids.iter().enumerate() {
                    grads[i] += g[pid] / (samples.len() as f64);
                }
            }
            opt.step(&mut self.params, &grads, lr);
        }
        let mut energies: Vec<f64> = samples.iter().map(|x| self.energy(x)).collect();
        energies.sort_by(|a, b| a.total_cmp(b));
        let p99 = ((energies.len() as f64) * 0.99) as usize;
        self.threshold = energies[p99.min(energies.len() - 1)].max(1e-4) * 1.5;
    }

    pub fn predict_anomaly(&self, x: &[f64]) -> bool {
        self.energy(x) > self.threshold
    }

    /// Explainability: per-edge coboundary inconsistency energy $\|\delta_0 x\|_e^2$.
    pub fn attribute(&self, x: &[f64]) -> Vec<f64> {
        self.edges
            .iter()
            .enumerate()
            .map(|(idx, &(u, v))| {
                if u < x.len() && v < x.len() {
                    let diff = self.params[2 * idx] * x[u] - self.params[2 * idx + 1] * x[v];
                    diff * diff
                } else {
                    0.0
                }
            })
            .collect()
    }
}
