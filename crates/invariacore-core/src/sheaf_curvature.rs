#![allow(clippy::needless_range_loop)]
//! Paper 82a: Sheaf Gradient Energy & Zero-Heap Hutchinson HVP Trace Estimator (#![no_std]).

/// Compute scalar sheaf Dirichlet/gradient energy `0.5 * sum_{(u,v,w)} w * (x_u - x_v)^2`.
pub fn sheaf_gradient_energy(edges: &[(usize, usize, f64)], state: &[f64]) -> f64 {
    let n = state.len();
    let mut energy = 0.0_f64;
    for &(u, v, w) in edges {
        if u < n && v < n && u != v && w.is_finite() {
            let d = state[u] - state[v];
            energy += 0.5 * w * d * d;
        }
    }
    energy
}

/// Zero-Heap Hutchinson trace estimator for the sheaf Hessian/Laplacian `Tr(L)` using
/// `n_probes` deterministic SplitMix64 Rademacher probes (`±1`).
/// Caller provides `scratch` with `scratch.len() >= 2 * n_nodes`.
pub fn hutchinson_hvp_trace(
    edges: &[(usize, usize, f64)],
    n_nodes: usize,
    n_probes: usize,
    seed: u64,
    scratch: &mut [f64],
) -> f64 {
    if n_nodes == 0 || n_probes == 0 || scratch.len() < 2 * n_nodes {
        return 0.0;
    }
    let (v, hv) = scratch.split_at_mut(n_nodes);
    let hv = &mut hv[..n_nodes];

    let mut state = seed.max(1);
    let mut total_trace = 0.0_f64;

    for _ in 0..n_probes {
        for i in 0..n_nodes {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            let bit = ((z ^ (z >> 31)) & 1) as usize;
            v[i] = if bit == 0 { 1.0 } else { -1.0 };
            hv[i] = 0.0;
        }
        for &(u, w_node, w) in edges {
            if u < n_nodes && w_node < n_nodes && u != w_node && w.is_finite() {
                let flux = w * (v[u] - v[w_node]);
                hv[u] += flux;
                hv[w_node] -= flux;
            }
        }
        let mut quad = 0.0_f64;
        for i in 0..n_nodes {
            quad += v[i] * hv[i];
        }
        total_trace += quad;
    }
    total_trace / (n_probes as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheaf_curvature_energy_and_hutchinson_trace_exactness() {
        let edges = [(0usize, 1usize, 2.0), (1, 2, 1.5), (2, 3, 3.0), (0, 3, 0.5)];
        // Smooth constant vector has 0 sheaf gradient energy
        assert_eq!(sheaf_gradient_energy(&edges, &[3.0, 3.0, 3.0, 3.0]), 0.0);
        // Non-constant vector has positive energy
        let e = sheaf_gradient_energy(&edges, &[0.0, 1.0, 2.0, 3.0]);
        assert!(e > 0.0);

        // Exact trace Tr(L) = 2 * sum w = 2 * (2.0 + 1.5 + 3.0 + 0.5) = 14.0
        let exact_trace = 14.0_f64;
        let mut scratch = [0.0_f64; 8];
        let est = hutchinson_hvp_trace(&edges, 4, 256, 42, &mut scratch);
        assert!(
            (est - exact_trace).abs() < 1.5,
            "Hutchinson trace {est} drifted from exact {exact_trace}"
        );
    }
}
