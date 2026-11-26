use alloc::vec::Vec;

/// O(N) Pool Adjacent Violators Algorithm (PAVA) enforcing H_1 >= H_2 >= ... >= H_N.
pub fn pava_nonincreasing(scores: &[f64]) -> Vec<f64> {
    let mut blocks: Vec<(f64, usize)> = Vec::with_capacity(scores.len());
    for &y in scores {
        blocks.push((y, 1));
        while blocks.len() >= 2 {
            let len = blocks.len();
            let (s_prev, c_prev) = blocks[len - 2];
            let (s_curr, c_curr) = blocks[len - 1];
            if (s_prev / (c_prev as f64)) < (s_curr / (c_curr as f64)) {
                blocks.pop();
                blocks[len - 2] = (s_prev + s_curr, c_prev + c_curr);
            } else {
                break;
            }
        }
    }

    let mut out = Vec::with_capacity(scores.len());
    for (sum, cnt) in blocks {
        let mean = sum / (cnt as f64);
        for _ in 0..cnt {
            out.push(mean);
        }
    }
    out
}
