# 9. Estimating large product-form networks

Approximation here is primarily a computational choice: the underlying model may already have an exact product form, but a full multiclass population grid may not fit. Validate against exact small instances, then use sensitivity, convergence checks, and bounds at scale. Never confuse algorithm convergence with proof that the chosen model represents production.

## 9.1 Approximate MVA routes

The hard dependency in exact multiclass MVA is the population one smaller in each chain. Approximate schemes close those dependencies through relationships among mean occupancies at the full population. This exchanges state storage for approximation error and iteration behavior.

### 9.1.1 Removing a representative customer

In the Bard–Schweitzer approximation, the class-r occupancy predicted after removal of one r customer is scaled by (Nᵣ−1)/Nᵣ; other class occupancies are treated as unchanged for that removal. With Nᵣ = 4 and estimated Lᵢᵣ = 2, that term becomes 1.5. This is exact for uniform fractional removal under a fixed occupancy/share assumption, not for the changed equilibrium itself. Sensitivity can be poor near contention transitions.

### 9.1.2 Correcting an approximation using its own consistency

A self-correcting approximation improves the naive population-change estimates by revising them through a recurrence or neighboring estimates. Compare the fixed point against small exact populations and boundary cases; an iteration residual can be small while an approximation bias remains substantial.

#### 9.1.2.1 Single servers

Start from feasible occupancies, predict residence from the reduced-population estimates, and recompute each class throughput from its response and think time. For each chain check that XᵣZᵣ + ΣᵢLᵢᵣ = Nᵣ. This detects bookkeeping errors but does not confirm that the residence prediction was exact.

#### 9.1.2.2 Multiple servers

A backlog of three jobs at a node with four servers and a backlog of three at a single server are physically different. Multiple-server corrections need to represent the contribution of all-busy arrivals, not just add a multiple of mean occupancy. Near k-server saturation, explicitly compare against an exact marginal or independent simulation.

#### 9.1.2.3 Extending the correction

More information about neighboring population states or additional correction terms can reduce systematic error at the cost of extra operations and more complicated iteration behavior. Gain is workload-dependent. Track the effect on each class separately: a small aggregate response error can hide a large error for a light class.

## 9.2 Summation-based approximation

Exploit sums over node occupancies and related performance contributions without solving the entire exact normalization problem. Preserve the role of the closed population constraint: a system-wide residual matters, not just the plausibility of each predicted queue in isolation.

### 9.2.1 One chain

At a trial throughput, convert each node to a model-specific occupancy estimate; combine the estimates with think-center occupancy and reconcile the fixed total. For intuition, a surrogate with X = 0.4 cycles/s, Z = 5 s, and device counts 4 and 2 implies population 8; it cannot represent population 10 without adjustment. This population check is not itself a summation-method error bound.

### 9.2.2 More than one chain

Now enforce a population sum for each class/chain, while estimates at a shared node depend on several class throughputs. Aggregate CPU occupancy is insufficient: a predicted total of four can satisfy the station load while putting three users in the wrong class. Test degenerate cases such as one class with no jobs and demand-one scales shared across all nodes.

## 9.3 Bottleneck-based approximation

Reason from the capacity limiter first and then retain enough model detail to represent the transition from low population to saturation. A hot center can explain throughput while providing too little information to split the queueing delay between near-tied resources.

### 9.3.1 Choosing the initial throughput estimate

For a single class with think Z, total demand D, maximum single-server demand Dmax, and N customers, an initial throughput ceiling is min[N/(Z+D), 1/Dmax]. If Z = 4, D = 3, Dmax = 2 and N = 3, the two ceilings are 3/7 and 1/2 cycles/s. Neither ceiling is a guarantee: revise downward as the model adds queueing.

### 9.3.2 One class and a dominant station

At large population in a product-form model with a fixed single bottleneck, a disproportionate number of additional jobs accumulate there. For two single servers with demands 2 and 1, throughput trends toward 1/2 cycles/s. If the second demand rises to 1.99, throughput is still capped by 1/2 but the second station's occupancy may be substantial. Check predicted response as well as throughput.

### 9.3.3 Many classes and competing bottlenecks

For each single server i, physically plausible class throughputs satisfy ΣᵣXᵣDᵢᵣ ≤ 1. If CPU demand per A/B cycle is 2/0.5 and disk demand is 0.5/2, either node can be limiting depending on class mix. Do not assume a bottleneck identified on a batch workload still limits throughput on an interactive-heavy workload.

## 9.4 Checking the answer with bounds

A bound defines an allowed interval and signals inconsistency when a prediction escapes it. It is not a confidence interval and does not assign probabilities to errors.

### 9.4.1 Low-population and saturation limits

Single-class, single-server capacity imposes X ≤ 1/Dmax; minimum cycle time imposes X ≤ N/(D+Z). Doubling the bottleneck until another station becomes limiting shifts the first ceiling; adding customers to an already saturated bottleneck generally raises response more than throughput. The interactive response relation R = N/X − Z converts throughput bounds to response bounds with reversed endpoint order.

### 9.4.2 Using the distribution of service demands

Balanced Job Bounds sharpen simple ceilings for the supported closed models by comparing systems in which demand is distributed differently across stations. At N = 1, unequal demands (2,1) and equal demands (1.5,1.5) give the same zero-think throughput 1/3; at larger N their bottleneck capacities differ. Use a bound explicitly derived for the appropriate comparison and population regime; do not assume the balanced system predicts the actual queue lengths.

## 9.5 Workload variability and changing mixes

A workload scenario is not just its average demand. A baseline with mostly CPU-heavy sessions may have a different limiting node than a later I/O-heavy phase. Evaluate plausible workload states separately, then justify any averaging. In general the throughput at an average demand vector is not the average of throughputs under varying demand. If transient effects persist between phases, a sequence of independent steady-state predictions may also be misleading.

## 9.6 How to defend an approximation result

Report inputs, assumptions, numerical residual, test against exact small cases, and sensitivity to near ties and mix changes. Compare by per-class throughput and residence as well as overall averages. Use bounds to catch impossible answers; where a decision changes across the allowed interval, measure or simulate before committing resources.

**Self-check.** Two approximations are within 1% of one another and both predict 1.03 cycles/s from a station with 1.1 s demand per cycle. Which is more credible? **Answer:** Neither as stated. The station would need utilization 1.133, violating the 1/1.1 throughput ceiling. Check normalization and visit-adjusted demand before comparing the solvers.
