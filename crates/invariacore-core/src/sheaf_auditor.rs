use alloc::vec;
use alloc::vec::Vec;
use libm::{fabs, sqrt};

#[derive(Clone, Copy, Debug)]
pub struct SheafEdge {
    pub u: usize,
    pub v: usize,
    pub f_u: f64,
    pub f_v: f64,
}

#[derive(Clone, Debug)]
pub struct SheafReport {
    pub dirichlet_energy: f64,
    pub common_mode_shift: f64,
    pub obstructed_nodes: Vec<usize>,
}

/// Layer 2 (P35): Cellular Sheaf Laplacian & H^1 Topological Obstruction Auditor.
#[derive(Clone, Debug)]
pub struct SheafAuditor {
    pub n_nodes: usize,
    pub edges: Vec<SheafEdge>,
}

impl SheafAuditor {
    pub fn new(n_nodes: usize, edges: Vec<SheafEdge>) -> Self {
        Self { n_nodes, edges }
    }

    pub fn audit(&self, node_values: &[f64], node_threshold: f64) -> SheafReport {
        assert_eq!(node_values.len(), self.n_nodes);
        let mut energy = 0.0;
        let mut node_err = vec![0.0; self.n_nodes];

        for e in &self.edges {
            let diff = e.f_u * node_values[e.u] - e.f_v * node_values[e.v];
            let sq = diff * diff;
            energy += sq;
            node_err[e.u] += sq;
            node_err[e.v] += sq;
        }

        let mean = node_values.iter().sum::<f64>() / (self.n_nodes.max(1) as f64);
        let obstructed_nodes = node_err
            .iter()
            .enumerate()
            .filter_map(|(i, &val)| {
                if sqrt(val) > node_threshold {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();

        SheafReport {
            dirichlet_energy: energy,
            common_mode_shift: fabs(mean),
            obstructed_nodes,
        }
    }
}
