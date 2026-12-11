"""Uniformization for small finite CTMCs, with a Poisson truncation budget."""
from math import ceil, exp, fsum, isfinite


def transient(rates, initial, time):
    """Return (subprobability row at time, exact-arithmetic L1 tail bound).

    Input rates has nonnegative off-diagonals and a zero diagonal; we infer
    each exit rate. Number of steps is bounded for this dense teaching solver.
    The bound controls Poisson truncation only, not floating-point error.
    """
    n = len(initial)
    if not n or len(rates) != n or any(len(row) != n for row in rates):
        raise ValueError("rates must be square and match the initial vector")
    if not isfinite(time) or time < 0:
        raise ValueError("time must be finite and nonnegative")
    if (any(not isfinite(x) or x < 0 for x in initial)
            or abs(fsum(initial) - 1) > 1e-14):
        raise ValueError("initial vector must be a probability row")
    if any(not isfinite(x) or x < 0 or (i == j and x != 0)
           for i, row in enumerate(rates) for j, x in enumerate(row)):
        raise ValueError("supply nonnegative jump rates with a zero diagonal")
    exits = [sum(row) for row in rates]
    rate = max(exits)
    if not isfinite(rate):
        raise ValueError("exit rate overflow")
    if time == 0 or rate == 0:
        return list(initial), 0.0
    mean = rate * time
    if not isfinite(mean) or mean > 240_000:
        raise ValueError("uniformization budget exceeded; use another solver")
    if mean == 0:  # nonzero product underflow, below absolute tolerance
        return list(initial), 1e-12
    steps = max(1, ceil(mean / 24))
    theta = mean / steps
    kernel = [[x / rate if i != j else 1 - exits[i] / rate
               for j, x in enumerate(row)] for i, row in enumerate(rates)]
    goal = 1e-12 / steps
    out = list(initial)
    for _ in range(steps):
        power = out
        weight = exp(-theta)
        out = [weight * x for x in power]
        k = 0
        while True:
            next_weight = weight * theta / (k + 1)
            ratio = theta / (k + 2)
            # Ratios decrease after k+1; geometric series bounds omitted mass.
            if ratio < 1 and next_weight / (1 - ratio) <= goal:
                break
            power = [sum(power[i] * kernel[i][j] for i in range(n)) for j in range(n)]
            for j in range(n):
                out[j] += next_weight * power[j]
            weight = next_weight
            k += 1
    return out, 1e-12


if __name__ == "__main__":
    rates = [[0, 0.25], [0.75, 0]]
    print("   t     up       down")
    for t in [0.0, 0.5, 2.0, 12.0, 60.0]:
        p, _ = transient(rates, [1.0, 0.0], t)
        print(f"{t:4.1f}  {p[0]:.6f}  {p[1]:.6f}")
