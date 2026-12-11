from itertools import product
from math import prod
import unittest

from examples.convolution import normalizers


class ConvolutionTests(unittest.TestCase):
    def test_fixture(self):
        self.assertEqual(normalizers([1, 1], [[.5, .5], [1, 2]], 2),
                         [1., 3., 6.5])
        for v, mu, n in [([], [], 0), ([1], [[0]], 1),
                         ([2], [[]], 1), ([1], [[1]], -1)]:
            with self.assertRaises(ValueError):
                normalizers(v, mu, n)

    def test_exhaustive_grid(self):
        for centers in range(1, 4):
            for opts in product(range(4), repeat=centers):
                v = [1. + (x % 2) for x in opts]
                mu = [[1. + (x//2)*k for k in range(1, 7)] for x in opts]
                g = normalizers(v, mu, 6)
                for n in range(7):
                    total = 0.
                    completions = [0.] * centers
                    for state in product(range(n+1), repeat=centers):
                        if sum(state) != n:
                            continue
                        weight = prod(v[i]**c / prod(mu[i][:c])
                                      for i, c in enumerate(state))
                        total += weight
                        for i,c in enumerate(state):
                            if c:
                                completions[i] += weight * mu[i][c-1]
                    self.assertAlmostEqual(total, g[n], places=10)
                    x = g[n-1]/g[n] if n else 0.
                    for i, flux in enumerate(completions):
                        self.assertAlmostEqual(flux / total, v[i] * x)
