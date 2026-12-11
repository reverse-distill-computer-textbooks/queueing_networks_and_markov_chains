//! Small dense finite CTMC uniformization with Poisson tail truncation.
pub fn transient(rates: &[Vec<f64>], initial: &[f64], time: f64)
    -> Result<(Vec<f64>, f64), &'static str>
{
    let n = initial.len();
    if n == 0 || rates.len() != n || rates.iter().any(|row| row.len() != n) {
        return Err("rates must be square and match the initial vector");
    }
    if !time.is_finite() || time < 0.0 { return Err("invalid time"); }
    if initial.iter().any(|&x| !x.is_finite() || x < 0.0)
        || (initial.iter().sum::<f64>() - 1.0).abs() > 1e-14
    {
        return Err("invalid initial probability row");
    }
    let mut exits = vec![0.0; n];
    for (i, row) in rates.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if !x.is_finite() || x < 0.0 || (i == j && x != 0.0) {
                return Err("supply nonnegative jump rates with zero diagonal");
            }
            exits[i] += x;
        }
    }
    let rate = exits.iter().copied().fold(0.0, f64::max);
    if !rate.is_finite() { return Err("exit rate overflow"); }
    if rate == 0.0 || time == 0.0 { return Ok((initial.to_vec(), 0.0)); }
    let mean = rate * time;
    if mean == 0.0 { return Ok((initial.to_vec(), 1e-12)); }
    if !mean.is_finite() || mean > 240_000.0 {
        return Err("uniformization budget exceeded; use another solver");
    }
    let steps = (mean / 24.0).ceil().max(1.0) as usize;
    let theta = mean / steps as f64;
    let kernel: Vec<Vec<f64>> = rates.iter().enumerate().map(|(i, row)| {
        row.iter().enumerate().map(|(j, &x)| {
            if i == j { 1.0 - exits[i] / rate } else { x / rate }
        }).collect()
    }).collect();
    let goal = 1e-12 / steps as f64;
    let mut out = initial.to_vec();
    let mut next = vec![0.0; n];
    for _ in 0..steps {
        let mut power = out.clone();
        let mut weight = (-theta).exp();
        for x in &mut out { *x *= weight; }
        let mut k = 0;
        loop {
            let next_weight = weight * theta / (k + 1) as f64;
            let ratio = theta / (k + 2) as f64;
            if ratio < 1.0 && next_weight / (1.0 - ratio) <= goal { break; }
            next.fill(0.0);
            for (row, &p) in kernel.iter().zip(&power) {
                for (contribution, &x) in next.iter_mut().zip(row) {
                    *contribution += p * x;
                }
            }
            for (r, &p) in out.iter_mut().zip(&next) { *r += next_weight * p; }
            std::mem::swap(&mut power, &mut next);
            weight = next_weight;
            k += 1;
        }
    }
    Ok((out, 1e-12))
}

fn main() {
    let rates = [vec![0.0, 0.25], vec![0.75, 0.0]];
    println!("   t     up       down");
    for t in [0.0, 0.5, 2.0, 12.0, 60.0] {
        let (p, _) = transient(&rates, &[1.0, 0.0], t).unwrap();
        println!("{t:4.1}  {:.6}  {:.6}", p[0], p[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(p: &[f64], q: &[f64], tail: f64) {
        assert!(p.iter().all(|&x| x >= 0.0));
        let err = p.iter().zip(q).map(|(a,b)| (a-b).abs()).sum::<f64>();
        assert!(err <= tail + 5e-13, "{p:?} vs {q:?} err={err}");
    }

    #[test]
    fn analytic_two_state_grid() {
        let grid = [0.0, 0.05, 0.2, 1.0, 3.0, 12.0];
        for a in grid {
            for b in grid {
                for t in [0.0, 0.001, 0.1, 1.0, 6.0, 30.0, 70.0] {
                    for q in [0.0, 0.2, 1.0] {
                        let jump = a + b;
                        let expected = if jump == 0.0 { q } else {
                            let stationary = b / jump;
                            stationary + (q - stationary) * f64::exp(-jump * t)
                        };
                        let (p, tail) = transient(&[vec![0.0,a],vec![b,0.0]], &[q,1.0-q], t).unwrap();
                        check(&p, &[expected, 1.0-expected], tail);
                    }
                }
            }
        }
    }

    #[test]
    fn erlang_first_passage_grid() {
        for rate in [0.1, 1.0, 25.0] {
            for t in [0.0, 0.001, 0.1, 1.0, 12.0, 60.0] {
                let x: f64 = rate*t;
                let z = (-x).exp();
                let (p, tail) = transient(&[vec![0.0,rate,0.0],vec![0.0,0.0,rate],vec![0.0;3]], &[1.0,0.0,0.0],t).unwrap();
                check(&p, &[z,x*z,1.0-z-x*z], tail);
            }
        }
    }

    #[test]
    fn invalid_and_tiny() {
        assert!(transient(&[vec![0.0]], &[1.0], -1.0).is_err());
        assert!(transient(&[vec![1.0]], &[1.0], 1.0).is_err());
        assert!(transient(&[vec![0.0,1.0],vec![1.0,0.0]], &[1.0,0.0], 1e6).is_err());
        let (p, tail) = transient(&[vec![0.0,1.0],vec![1.0,0.0]], &[1.0,0.0], f64::from_bits(1)).unwrap();
        check(&p, &[1.0,0.0], tail);
    }
}
