//! Paper 104: Exact Discrete Polygonal Gauss Linking Number via van Oosterom-Strackee Solid Angle (`#![no_std]`, Zero-Heap).
//!
//! Computes exact `Lk(gamma_1, gamma_2) in Z` in `O(M_1 * M_2)` without heap allocations by
//! splitting each skew segment-pair parallelogram into two oriented spherical triangles.

#[inline]
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn norm3(a: [f64; 3]) -> f64 {
    libm::sqrt(dot3(a, a))
}

/// Exact van Oosterom-Strackee signed solid angle `Omega` subtended by triangle `(u, v, w)` at the origin.
#[inline]
pub fn solid_angle_triangle(u: [f64; 3], v: [f64; 3], w: [f64; 3]) -> f64 {
    let lu = norm3(u);
    let lv = norm3(v);
    let lw = norm3(w);
    if lu <= 1e-15 || lv <= 1e-15 || lw <= 1e-15 {
        return 0.0;
    }
    let det = dot3(u, cross3(v, w));
    let denom = lu * lv * lw + dot3(u, v) * lw + dot3(v, w) * lu + dot3(w, u) * lv;
    2.0 * libm::atan2(det, denom)
}

/// Exact discrete Gauss Linking Number `Lk(loop_a, loop_b)` for closed 3D polygonal loops
/// (`loop_a[k] -> loop_a[(k+1) % M1]`, `loop_b[l] -> loop_b[(l+1) % M2]`), `O(M1 * M2)`, Zero-Heap.
pub fn gauss_linking_number(loop_a: &[[f64; 3]], loop_b: &[[f64; 3]]) -> f64 {
    let m1 = loop_a.len();
    let m2 = loop_b.len();
    if m1 < 2 || m2 < 2 {
        return 0.0;
    }
    let mut omega_total = 0.0_f64;
    for i in 0..m1 {
        let a0 = loop_a[i];
        let a1 = loop_a[(i + 1) % m1];
        for j in 0..m2 {
            let b0 = loop_b[j];
            let b1 = loop_b[(j + 1) % m2];
            // Exact planar parallelogram S(t1, t2) = b(t2) - a(t1) corners -> two oriented triangles
            let r00 = sub3(b0, a0);
            let r01 = sub3(b1, a0);
            let r11 = sub3(b1, a1);
            let r10 = sub3(b0, a1);
            omega_total +=
                solid_angle_triangle(r00, r01, r11) + solid_angle_triangle(r00, r11, r10);
        }
    }
    omega_total / (4.0 * core::f64::consts::PI)
}

/// Nearest integer topological winding/linking invariant `round(Lk)`.
#[inline]
pub fn gauss_linking_integer(loop_a: &[[f64; 3]], loop_b: &[[f64; 3]]) -> i64 {
    libm::round(gauss_linking_number(loop_a, loop_b)) as i64
}

/// Minimum Euclidean vertex-to-vertex separation distance `d_min` between two loops.
pub fn min_vertex_separation(loop_a: &[[f64; 3]], loop_b: &[[f64; 3]]) -> f64 {
    let mut d2_min = f64::INFINITY;
    for &pa in loop_a {
        for &pb in loop_b {
            let d = sub3(pa, pb);
            let d2 = dot3(d, d);
            if d2 < d2_min {
                d2_min = d2;
            }
        }
    }
    if d2_min.is_finite() {
        libm::sqrt(d2_min)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_hopf_pair<const N: usize>(turns_b: usize) -> ([[f64; 3]; N], [[f64; 3]; N]) {
        let mut a = [[0.0_f64; 3]; N];
        let mut b = [[0.0_f64; 3]; N];
        let tau = 2.0 * core::f64::consts::PI;
        for (i, slot) in a.iter_mut().enumerate() {
            let th = tau * (i as f64) / (N as f64);
            *slot = [libm::cos(th), libm::sin(th), 0.0];
        }
        for (j, slot) in b.iter_mut().enumerate() {
            let th = (turns_b as f64) * tau * (j as f64) / (N as f64);
            *slot = [1.0 + 0.65 * libm::cos(th), 0.0, 0.65 * libm::sin(th)];
        }
        (a, b)
    }

    #[test]
    fn test_gauss_linking_exact_integer_monotone_warp_and_noise_stability() {
        // 1) Exact integers: unlinked = 0, Hopf = +-1, doubly wound = +-2
        let (a_hopf, b_hopf) = make_hopf_pair::<32>(1);
        let lk_hopf = gauss_linking_number(&a_hopf, &b_hopf);
        assert!(
            libm::fabs(libm::fabs(lk_hopf) - 1.0) < 1e-12,
            "Hopf link must equal +-1.0 exactly, got {lk_hopf}"
        );
        assert_eq!(gauss_linking_integer(&a_hopf, &b_hopf).abs(), 1);

        let (a2, b2) = make_hopf_pair::<48>(2);
        let lk2 = gauss_linking_number(&a2, &b2);
        assert!(
            libm::fabs(libm::fabs(lk2) - 2.0) < 1e-12,
            "Double link must equal +-2.0 exactly, got {lk2}"
        );

        let mut b_unlinked = b_hopf;
        for p in &mut b_unlinked {
            p[0] += 3.0;
        }
        let lk0 = gauss_linking_number(&a_hopf, &b_unlinked);
        assert!(
            libm::fabs(lk0) < 1e-12,
            "Unlinked must equal 0.0, got {lk0}"
        );

        // 2) Topological invariance under nonlinear monotone diffeomorphism phi(z) = a*z + b*z^3
        let phi = |v: f64| 1.2 * v + 0.35 * v * v * v;
        let mut a_warp = a_hopf;
        let mut b_warp = b_hopf;
        for p in &mut a_warp {
            *p = [phi(p[0]), phi(p[1]), phi(p[2])];
        }
        for p in &mut b_warp {
            *p = [phi(p[0]), phi(p[1]), phi(p[2])];
        }
        let lk_warp = gauss_linking_number(&a_warp, &b_warp);
        assert!(
            libm::fabs(lk_warp - lk_hopf) < 1e-12,
            "Nonlinear monotone warp altered Lk: before={lk_hopf}, after={lk_warp}"
        );

        // 3) Stability under deterministic SEED=42 vertex perturbations with norm < d_min / 2
        let d_min = min_vertex_separation(&a_hopf, &b_hopf);
        let eps = 0.20 * d_min; // strictly < d_min / 2
        let mut state: u64 = 42;
        let mut next_unit = || -> f64 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let u = ((state >> 11) as f64) / ((1u64 << 53) as f64);
            2.0 * u - 1.0
        };
        let mut a_noisy = a_hopf;
        let mut b_noisy = b_hopf;
        for p in a_noisy.iter_mut().chain(b_noisy.iter_mut()) {
            let d = [next_unit(), next_unit(), next_unit()];
            let inv_n = eps / norm3(d).max(1e-12);
            p[0] += d[0] * inv_n;
            p[1] += d[1] * inv_n;
            p[2] += d[2] * inv_n;
        }
        let lk_noisy = gauss_linking_number(&a_noisy, &b_noisy);
        assert!(
            libm::fabs(lk_noisy - lk_hopf) < 1e-12,
            "Sub-half-clearance noise altered Lk: before={lk_hopf}, after={lk_noisy}"
        );
    }
}
