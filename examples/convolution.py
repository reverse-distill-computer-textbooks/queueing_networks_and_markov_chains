"""Closed single-class product-form network with occupancy-dependent service."""
from math import isfinite


def normalizers(visits, rates, population):
    """Rates[i][n-1] is aggregate completion rate at center i with n jobs.

    For visit ratios v and service rates mu, the single-center weight is
    w(0)=1, w(n)=w(n-1)*v/mu(n). Fold centers by truncated convolution.
    Educational arithmetic only: rescale time and limit populations to
    avoid overflow/underflow of unnormalized coefficients.
    """
    if population < 0 or not visits or len(visits) != len(rates):
        raise ValueError("bad network shape or population")
    g = [1.] + [0.] * population
    for v, rate in zip(visits, rates):
        if not isfinite(v) or v <= 0 or len(rate) < population:
            raise ValueError("bad visit ratio or missing rates")
        w = [1.]
        for mu in rate[:population]:
            if not isfinite(mu) or mu <= 0:
                raise ValueError("service rates must be positive and finite")
            w.append(w[-1] * (v / mu))
        g = [sum(g[k-j] * w[j] for j in range(k+1))
             for k in range(population+1)]
        if any(not isfinite(x) or x <= 0 for x in g):
            raise ValueError("normalizer outside floating-point range")
    return g


if __name__ == "__main__":
    g = normalizers([1., 1.], [[.5]*5, list(range(1, 6))], 5)
    print("jobs normalizer cycle-throughput")
    for n in range(1, len(g)):
        print(f"{n} {g[n]:.6f} {g[n-1]/g[n]:.6f}")
