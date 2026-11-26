#[derive(Clone, Copy, Debug)]
struct Node {
    val: f64,
    lhs: usize,
    rhs: usize,
    d_lhs: f64,
    d_rhs: f64,
}

#[derive(Default, Clone, Debug)]
pub struct Tape {
    nodes: Vec<Node>,
}

impl Tape {
    pub fn new() -> Self {
        Self {
            nodes: Vec::with_capacity(256),
        }
    }

    pub fn val(&self, idx: usize) -> f64 {
        self.nodes[idx].val
    }

    pub fn leaf(&mut self, val: f64) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val,
            lhs: usize::MAX,
            rhs: usize::MAX,
            d_lhs: 0.0,
            d_rhs: 0.0,
        });
        idx
    }

    pub fn add(&mut self, a: usize, b: usize) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val: self.nodes[a].val + self.nodes[b].val,
            lhs: a,
            rhs: b,
            d_lhs: 1.0,
            d_rhs: 1.0,
        });
        idx
    }

    pub fn sub(&mut self, a: usize, b: usize) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val: self.nodes[a].val - self.nodes[b].val,
            lhs: a,
            rhs: b,
            d_lhs: 1.0,
            d_rhs: -1.0,
        });
        idx
    }

    pub fn mul(&mut self, a: usize, b: usize) -> usize {
        let (va, vb) = (self.nodes[a].val, self.nodes[b].val);
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val: va * vb,
            lhs: a,
            rhs: b,
            d_lhs: vb,
            d_rhs: va,
        });
        idx
    }

    pub fn scale(&mut self, a: usize, c: f64) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val: self.nodes[a].val * c,
            lhs: a,
            rhs: usize::MAX,
            d_lhs: c,
            d_rhs: 0.0,
        });
        idx
    }

    pub fn sq(&mut self, a: usize) -> usize {
        let va = self.nodes[a].val;
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val: va * va,
            lhs: a,
            rhs: usize::MAX,
            d_lhs: 2.0 * va,
            d_rhs: 0.0,
        });
        idx
    }

    pub fn tanh(&mut self, a: usize) -> usize {
        let t = self.nodes[a].val.tanh();
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val: t,
            lhs: a,
            rhs: usize::MAX,
            d_lhs: 1.0 - t * t,
            d_rhs: 0.0,
        });
        idx
    }

    pub fn relu(&mut self, a: usize) -> usize {
        let va = self.nodes[a].val;
        let (val, d) = if va > 0.0 { (va, 1.0) } else { (0.0, 0.0) };
        let idx = self.nodes.len();
        self.nodes.push(Node {
            val,
            lhs: a,
            rhs: usize::MAX,
            d_lhs: d,
            d_rhs: 0.0,
        });
        idx
    }

    pub fn backward(&self, loss_idx: usize) -> Vec<f64> {
        let mut grads = vec![0.0; self.nodes.len()];
        grads[loss_idx] = 1.0;
        for i in (0..=loss_idx).rev() {
            let g = grads[i];
            if g == 0.0 {
                continue;
            }
            let n = &self.nodes[i];
            if n.lhs != usize::MAX {
                grads[n.lhs] += g * n.d_lhs;
            }
            if n.rhs != usize::MAX {
                grads[n.rhs] += g * n.d_rhs;
            }
        }
        grads
    }
}

#[derive(Clone, Debug)]
pub struct AdamState {
    m: Vec<f64>,
    v: Vec<f64>,
    t: usize,
}

impl AdamState {
    pub fn new(n: usize) -> Self {
        Self {
            m: vec![0.0; n],
            v: vec![0.0; n],
            t: 0,
        }
    }

    pub fn step(&mut self, params: &mut [f64], grads: &[f64], lr: f64) {
        self.t += 1;
        let b1 = 0.9_f64;
        let b2 = 0.999_f64;
        let b1c = 1.0 - b1.powi(self.t as i32);
        let b2c = 1.0 - b2.powi(self.t as i32);
        for i in 0..params.len() {
            let g = grads[i].clamp(-10.0, 10.0);
            self.m[i] = b1 * self.m[i] + (1.0 - b1) * g;
            self.v[i] = b2 * self.v[i] + (1.0 - b2) * g * g;
            params[i] -= lr * (self.m[i] / b1c) / ((self.v[i] / b2c).sqrt() + 1e-8);
        }
    }
}
