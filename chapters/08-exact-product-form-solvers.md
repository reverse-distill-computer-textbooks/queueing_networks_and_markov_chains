# 8. Exact solvers for product-form networks

Once a product-form model is justified, there is still a choice: calculate normalization constants and probabilities, or compute means by population recursion. Compare both on a small network before trusting either on a large one. [Run the normalization and convolution lab](../start.md#convolution-lab) to see the difference between enumerating complete states and reusing intermediate totals.

## 8.1 Normalization as a convolution

With station weights fₘ(k), let Gₘ(n) denote the normalization constant for the first m stations at population n. Split on the occupancy k of station m. The identity Gₘ(n) = Σₖ₌₀ⁿ fₘ(k)Gₘ₋₁(n−k) accounts for every feasible state exactly once, with G₀(0) = 1 and G₀(n>0) = 0. Use scaling or log arithmetic when the weights span orders of magnitude.

### 8.1.1 One closed population

For a load-independent single server with fₘ(k) = Dₘᵏ, the convolution reduces to Gₘ(n) = Gₘ₋₁(n) + DₘGₘ(n−1). For two stations with demands (3,1), the coefficients are G(0) = 1, G(1) = 4, and G(2) = 13. The throughput under this cycle normalization at N = 2 is G(1)/G(2) = 4/13. If demands are rescaled to a better unit, convert the final throughput back to its original units.

### 8.1.2 Several closed populations

Replace n by a vector of chain populations and sum over feasible local class count vectors. For shared exponential FCFS centers with class-independent service times, local occupancy factors can still differ through class-specific visits, and the multinomial coefficient counts possible orderings in the aggregated state. Complexity grows as the product of the population-grid dimensions; adding a new chain is not analogous to adding a single extra row.

## 8.2 Mean value recursion

Mean value analysis (MVA) eliminates the normalization step when only selected means are required. A tagged arrival in a qualifying closed product form sees an arrival distribution associated with the population with its tag removed. It is this arrival theorem, not an assumption of Poisson input, that drives the recursion.

### 8.2.1 One closed class

For load-independent single servers, Rᵢ(n) = Dᵢ[1 + Lᵢ(n−1)], X(n) = n/[Z + ΣᵢRᵢ(n)], and Lᵢ(n) = X(n)Rᵢ(n), with R interpreted per cycle and D visit-adjusted. In the demand-(3,1) example with Z = 0, n = 1 yields L = (0.75,0.25). At n = 2, R = (5.25,1.25) and X = 2/6.5 = 4/13, matching convolution. The departure rate is not 2 jobs per second merely because there are two customers.

### 8.2.2 Several closed classes

For class r at a suitably load-independent shared node, use the occupancy of the entire station at vector N−eᵣ in the corresponding residence-time step. A state with Nᵣ = 0 contributes no throughput for r; skip that recursion edge rather than indexing a negative population. Use exact multiclass recursion on a tractable grid and as a calibration point for approximations.

### 8.2.3 External and cycling customers together

In a compatible mixed network, open classes compete for stations even when the closed arrival theorem is used for a closed chain. Their rates remain external inputs; closed throughputs are outputs. For example, at a compatible station with open demand accounting for 0.3 busy fraction, the closed part cannot consume 0.8 more. Do not simply delete the open traffic and solve the closed model in isolation.

### 8.2.4 Rates that depend on population

Mean occupancy alone generally does not recover time spent at different service capacities. Two node laws can share the same average occupancy yet expose arrivals to different numbers of idle servers. Track the needed marginal occupancy probabilities or solve with station factors appropriate to the state-dependent rates.

#### 8.2.4.1 Load-dependent closed networks

For a node whose aggregate service rate with k jobs is μ(k), a visit-weight factor is f(k) = Vᵏ/[μ(1)…μ(k)]. For a two-server node at 4 visits/s per server and V = 1, the second factor is 1/(4×8), not 1/4². This changes the closed normalization as well as the effective residence times.

#### 8.2.4.2 Load-dependent mixed networks

At a load-dependent station in a mixed model, open customers also affect the capacity state seen by closed customers. If per-node factors support the mixed model, sum over open occupancies when constructing the closed-node quantities and check existence of the open tail normalizer. Conditioning on only the closed count can yield the wrong service rate; truncation needs a tail/error check.

## 8.3 Recursing by chain

RECAL (recursion by chain) reorganizes how the exact normalization constants of a closed multichain product-form network are computed. Unlike convolution that removes a station and distributes its population across the rest, this approach removes one customer of a specified chain and relates the resulting normalizers through adjusted node multiplicities. Different recursion axes yield different memory and time costs; choose after counting both chains and station types, not just the total number of jobs. Once computed, normalizers for neighboring populations give throughput ratios such as G(N−eᵣ)/G(N) under the chosen cycle normalization. Compare those ratios and selected occupancies against a small convolution result before scaling up.

## 8.4 Substituting an equivalent flow center

Collapse a qualified subnetwork to a state-dependent service node with a rate derived from the subnetwork’s equilibrium flow as its resident population varies. This is useful when the outer model needs the response of the group rather than per-queue detail. A table indexed by internal job count preserves a saturation transition that a single constant rate would flatten.

### 8.4.1 Equivalence for one node

When collapsing a node to a flow representation, start from completion throughput given a resident count under the stated assumptions. A two-server exponential node with each server at 4/s has aggregate rates 0, 4, 8, 8, … as occupancy rises. Replace it by this service curve when retaining only population and completions; do not substitute the curve for the node’s full order-sensitive timing behavior.

### 8.4.2 Equivalence for a group

For suitable product-form aggregation, solve the isolated group at each resident count with reference visits calibrated to crossings. A two-station closed series with demands (3,1) can yield rates 1/4 at one internal job and 4/13 at two under the chosen cycle normalization. For a different boundary with repeated visits before exit, the cycle must be redefined: internal visit throughputs are not automatically boundary exit rates.

## 8.5 A solver-selection rule

Use convolution when weights, probabilities, and normalization quotients matter; MVA when qualifying mean outputs do; flow equivalence when a verified boundary reduction removes state. For diagnostics compare flow, population, and utilization residuals across methods. A wrong service discipline can survive agreement between two solvers that share the same wrong assumptions.

**Self-check.** A two-node network has rates (4,8) visits/s for one and two active jobs at one node. Can the one-job mean be reused unchanged when two jobs arrive? **Answer:** No. The service capacity and the distribution of existing jobs seen by an arrival are both occupancy-dependent, so use compatible load-dependent factors or a suitably richer recursion.
