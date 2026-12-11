from itertools import product
from math import exp
import unittest

from examples.transient import transient


class UniformizationTests(unittest.TestCase):
    def check_reference(self, actual, expected, bound):
        self.assertTrue(all(p >= 0 for p in actual))
        self.assertLessEqual(sum(abs(p-q) for p, q in zip(actual, expected)),
                             bound + 5e-13)  # separate rounding allowance

    def test_analytic_two_state_grid(self):
        rates = [0, 0.05, 0.2, 1, 3, 12]
        for a, b, t, q in product(rates, rates, [0, .001, .1, 1, 6, 30, 70], [0,.2,1]):
            alpha = a + b
            eq = b / alpha if alpha else q
            up = eq + (q-eq)*exp(-alpha*t)
            actual, bound = transient([[0,a],[b,0]], [q,1-q], t)
            self.check_reference(actual, [up,1-up], bound)

    def test_erlang_first_passage_grid(self):
        for rate, t in product([.1,1,25], [0,.001,.1,1,12,60]):
            x = rate*t
            z = exp(-x)
            actual, bound = transient([[0,rate,0],[0,0,rate],[0,0,0]], [1,0,0], t)
            self.check_reference(actual, [z,x*z,1-z-x*z], bound)

    def test_invalid_and_tiny(self):
        for rates, start, time in [([[0]],[1],-1), ([[1]],[1],1),
                                   ([[0,1],[1,0]],[1,0],1e6)]:
            with self.assertRaises(ValueError):
                transient(rates, start, time)
        actual, bound = transient([[0,1],[1,0]],[1,0],float.fromhex("0x0.0000000000001p-1022"))
        self.check_reference(actual, [1,0], bound)
