# Start here

An independent companion to *Queueing Networks and Markov Chains: Modeling and Performance Evaluation with Computer Science Applications* by Gunter Bolch, Stefan Greiner, Hermann de Meer, and Kishor S. Trivedi. The index follows the 1998 first edition. [Wiley confirms the edition and chapter pagination](https://onlinelibrary.wiley.com/doi/book/10.1002/0471200581), and the [library-held scan of the printed contents](https://www.gbv.de/dms/ilmenau/toc/240955684bolch.PDF) supply the nested numbering. Some headings in that scan have obvious OCR substitutions; numeric IDs follow the printed hierarchy. These notes use original explanations and model examples.

## Pick the right solver for the question

![Choosing a solver: transient, stationary product form, or state-based model](images/solver-choices.svg)

1. **What happens during recovery or startup?** Carry the initial state into a transient calculation. A server that starts up has immediate availability 1 even if its long-run availability is only 0.75.
2. **What limits stable throughput?** Check the network's assumptions. When product form holds, compute normalizers or use mean-value analysis instead of building all joint states.
3. **What if stages block, share buffers, or wait at a join?** Identify which dependencies invalidate the simpler model. Compare a reduced joint CTMC or a validated simulation before leaning on an approximation.
4. **What change is worth buying?** Optimize the metric and constraint people experience, not a convenient proxy. In a closed system a faster non-bottleneck may cut response at small loads but barely lift maximum throughput.

## Transient CTMC lab

Chapter 5 asks how to get a time-indexed probability row rather than a stationary one. Given a generator Q, take ω at least as large as the maximum exit rate and build the stochastic kernel P = I + Q/ω. Then p(t) = ∑ₖ Pr(Poisson(ωt) = k) p(0)Pᵏ. The clock sometimes makes virtual jumps; those preserve the original process because real transitions still occur at their original rates. For this dense teaching implementation the Poisson mean per segment is at most 24 to avoid underflow at k=0. Each segment drops only a small upper tail, bounded by a geometric series once successive terms decrease. Total truncation is at most 10⁻¹² in exact arithmetic for a normalized input; floating-point rounding is separate. The output is not silently renormalized. The solver caps the Poisson mean ωt to limit work; stiff or large sparse models warrant other methods.

In the runnable demo an initially up service fails at rate 0.25 and repairs at rate 0.75, both per hour. Its up probability after 2 h is 0.75 + 0.25 exp(−2) ≈ 0.783834. Stationarity predicts 0.75 and would be wrong for the 2 h question. The two ports check 756 two-state cases against closed form and 18 two-stage absorbing chains against an independent Erlang first-passage formula, including 0 time and long segmented horizons.

[Python uniformization](examples/transient.py) · [Rust uniformization](examples/transient.rs) · [Python analytic checks](tests/test_transient.py)

## Convolution lab

Chapter 8 computes closed product-form normalizers without enumerating occupancy tuples. For visit ratio vᵢ and total service rate μᵢ(k) at occupancy k, the station factor fᵢ(k) = ∏ⱼ₌₁ᵏ vᵢ/μᵢ(j), with fᵢ(0) = 1. Multiply the truncated series ∑ₖ fᵢ(k)zᵏ across stations using convolution. The coefficient G(n) at population n normalizes occupancy weights, and the cycle throughput is G(n−1)/G(n) when n ≥ 1. The ratio is measured on the visit-ratio scale; station i completes vᵢ times as many visits as there are full cycles.

For unit visits, CPU total rate 0.5/s at any nonempty occupancy, and disk rate k/s, the three weights for two customers are 4, 2 and 0.5. The normalizer is 6.5 and cycle throughput is 3/6.5 ≈ 0.461538/s. Compare against enumeration to see what the convolution avoids. The test also checks predicted flux at each center, not just the aggregate normalizer, over 588 small model/population configurations. Rates are supplied explicitly; shared resources, blocking, and arbitrary size-dependent service do not in general satisfy this product form.

[Python convolution](examples/convolution.py) · [Rust convolution](examples/convolution.rs) · [Python enumeration tests](tests/test_convolution.py)

## Reference orientation

The printed preface describes scope and notation; the glossary, bibliography, and index close the original book. This guide supplies its own searchable chapter index and directs readers to the 1998 Wiley edition for original citations, exercises, and page references. Chapter 12 describes historical tool workflows without assuming a specific current distribution or claiming those tools were run. The labs use only Python and Rust standard libraries.
