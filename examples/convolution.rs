//! Truncated convolution of occupancy weights. The service table contains
//! aggregate completion rates, not individual server rates or delay times.
pub fn normalizers(visits: &[f64], rates: &[Vec<f64>], n: usize)
    -> Result<Vec<f64>, &'static str>
{
    if visits.is_empty() || visits.len() != rates.len() {
        return Err("bad network shape");
    }
    let mut g = vec![0.; n + 1];
    g[0] = 1.;
    for (&v, rate) in visits.iter().zip(rates) {
        if !v.is_finite() || v <= 0. || rate.len() < n {
            return Err("bad visit ratio or missing rates");
        }
        let mut w = vec![1.];
        for (j, &mu) in rate.iter().take(n).enumerate() {
            if !mu.is_finite() || mu <= 0. { return Err("bad service rate"); }
            w.push(w[j] * (v / mu));
        }
        g = (0..=n).map(|k| (0..=k).map(|j| g[k-j] * w[j]).sum()).collect();
        if g.iter().any(|x| !x.is_finite() || *x <= 0.) {
            return Err("normalizer outside floating-point range");
        }
    }
    Ok(g)
}

fn main() {
    let g = normalizers(&[1., 1.], &[vec![0.5; 5], vec![1.,2.,3.,4.,5.]], 5)
        .unwrap();
    println!("jobs normalizer cycle-throughput");
    for n in 1..g.len() {
        println!("{n} {:.6} {:.6}", g[n], g[n-1] / g[n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture() {
        assert_eq!(normalizers(&[1.,1.], &[vec![0.5;2], vec![1.,2.]], 2)
                   .unwrap(), [1.,3.,6.5]);
        assert!(normalizers(&[], &[], 0).is_err());
        assert!(normalizers(&[1.], &[vec![0.]], 1).is_err());
        assert!(normalizers(&[1.], &[vec![]], 1).is_err());
    }

    #[test]
    fn exhaustive_grid() {
        for m in 1..=3u32 {
            for code in 0..4usize.pow(m) {
                let opts = (0..m).map(|j| (code / 4usize.pow(j)) % 4);
                let v: Vec<f64> = opts.clone().map(|x| 1. + (x % 2) as f64).collect();
                let mu: Vec<Vec<f64>> = opts
                    .map(|x| (1..=6).map(|k| (1 + (x/2)*k) as f64).collect())
                    .collect();
                let g = normalizers(&v, &mu, 6).unwrap();
                for n in 0..=6usize {
                    let mut total = 0.;
                    let mut flux = vec![0.; m as usize];
                    for code in 0..(n+1).pow(m) {
                        let counts: Vec<_> = (0..m)
                            .map(|j| (code / (n+1).pow(j)) % (n+1))
                            .collect();
                        if counts.iter().sum::<usize>() != n { continue; }
                        let weight: f64 = counts.iter().enumerate().map(|(i,&c)|
                            v[i].powi(c as i32) / mu[i][..c].iter().product::<f64>()
                        ).product();
                        total += weight;
                        for (i,&c) in counts.iter().enumerate() {
                            if c > 0 { flux[i] += weight * mu[i][c-1]; }
                        }
                    }
                    assert!((total - g[n]).abs() < 1e-10);
                    let x = if n == 0 { 0. } else { g[n-1]/g[n] };
                    for i in 0..m as usize {
                        assert!((flux[i]/total - v[i]*x).abs() < 1e-10);
                    }
                }
            }
        }
    }
}
