# 11. Designing around a measured bottleneck

Treat every parameter change as a design decision, not just a new simulation run. An optimizer needs a feasible set, a comparison rule, and a performance oracle. The oracle’s numerical and modeling errors matter whenever two candidates are close.

## 11.1 State the objective and the constraints

Write the feasible set before naming the winner. Throughput X(x), response R(x), and monetary cost C(x) have different units and slopes; report a Pareto frontier or impose constraints rather than add them with arbitrary weights. For example, choose the cheapest design with X ≥ 80 jobs/s and R ≤ 60 ms. If a $10 design scores (82, 64), a $12 design (81, 52), and a $16 design (93, 45), the $12 design wins; 64 ms fails even though throughput passes.

## 11.2 Use a population summation method as the performance oracle

In a closed product-form model, a summation over population states can estimate performance using state-weight ratios or economical approximations. Keep the workload (population, routing and think time) fixed while changing service or assignment. When using an approximation, resolve a near tie with a more accurate method; ranking error is the relevant failure, not just absolute error.

### 11.2.1 Spend a fixed resource budget on cycle throughput

Bottleneck utilization is X Dᵢ for a load-independent single server with demand Dᵢ per cycle. Thus X ≤ 1/max Dᵢ. If D=(10, 16) ms and you may halve one demand, halving CPU gives a 62.5 cycles/s upper bound while halving I/O gives 100 cycles/s. These bounds help prioritize a candidate, not prove its finite-population throughput. For one job and no think time the actual gains are 38.46→47.62 or 38.46→55.56 cycles/s, respectively.

### 11.2.2 Buy the cheapest feasible service allocation

For discrete configuration costs, keep only nondominated designs and test constraints with the chosen oracle. An estimate at 99.9 jobs/s with error ±1 is not a safe pass against a 100 jobs/s SLA. Instead require an engineering margin or calculate the estimate more accurately. Do not assume doubling cores halves a demand: multi-server and single-server speed changes are different queueing models.

### 11.2.3 Reduce mean response at a fixed closed workload

For fixed population N and mean think Z, the interactive law gives R=N/X−Z. Under these exact constraints a larger X implies a smaller mean R. For N=20 and Z=0.20 s, raising X from 50 to 60 cycles/s reduces R from 200 to 133.3 ms. With a changing workload, or class-specific or tail latency objectives, this shortcut no longer ranks the designs.

## 11.3 Switch to exact normalization for close decisions

For a closed single-class product-form network, keep per-center weights fᵢ(n), combine centers by convolution, and normalize with G(N). A demand or server change updates its affected center weights; cache partial convolutions around standardized candidates. For load-independent series single servers fᵢ(j)=Dᵢʲ, with demands measured per cycle. Exact here means exact for the model, not for physical hardware.

### 11.3.1 Rank candidates by consecutive normalizers

For two single-server centers visited once per cycle and two jobs, G(1)=D₁+D₂ and G(2)=D₁²+D₁D₂+D₂². X=G(1)/G(2). Holding total demand at 4 time units, (1,3) gives 4/13 cycles/unit while (2,2) gives 4/12. With one job they tie at 1/4. Why? Balancing does not reduce serial work; it lets two circulating jobs overlap more effectively.

### 11.3.2 Evaluate a storage hierarchy as both traffic and service

A hit-rate improvement changes the number of slow-level visits, not the slow level’s service time itself. If an operation always uses 2 µs at level one and misses with probability 0.2 to a device with mean service 25 µs, the lower-level demand is 5 µs per operation. Reducing the miss ratio to 0.1 lowers demand to 2.5 µs. Recompute timing, traffic, capacity and cost together; shared queues and correlated misses can defeat a model using just mean demands.

## Practice

**Q.** A closed system has 16 jobs, no think time, and 80 cycles/s. Can you infer its p99 complete-cycle time? **A.** No. The interactive law gives a 0.20 s mean, not the response-time distribution. **Q.** If design A is cheaper and faster by throughput, must it dominate? **A.** Only if throughput and cost capture the comparison; another constraint, such as per-class latency, can still disqualify it.
