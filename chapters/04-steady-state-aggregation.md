# 4. Reduce steady-state systems by separating scales

When a direct solution runs out of memory, look for tightly connected groups rather than dropping states arbitrarily. Write an irreducible discrete-time transition matrix P in blocks Pᵢⱼ. The vector πᵢ is the unnormalized probability of the states in group i. Set αᵢ = sum(πᵢ) and vᵢ = πᵢ/αᵢ. Aggregation gives α; disaggregation recovers each vᵢ. Two methods differ in how they handle cross-group probability flux. [Publisher chapter](https://doi.org/10.1002/0471200581.ch4).

## 4.1 One-pass approximation by local equilibration

Courtois-style reduction exploits rapid internal mixing compared with scarce intergroup moves. Approximate each group's conditional distribution using an isolated version of that group, then use it to average the outgoing flux. It is a capacity-planning tool when absolute accuracy is less important than solving a much smaller model. It is not a substitute for checking a tail-sensitive result.

### 4.1.1 Choose the substructures

Place states where common actions cause frequent transitions in the same group; reserve boundaries for exceptional events. For a two-clock storage model, let each group represent an operational or maintenance regime and each internal state represent a fast cache mode. Reorder states to expose blocks, but keep a mapping to original states so per-state rewards remain traceable.

### 4.1.2 Check whether the scales really separate

Compare exit rates with a group's mixing rate, not with the single largest edge. A group with probability 0.005 of exit per step and internal relaxation about 4 steps is plausible; a group with the same exit probability but two internal regions exchanging mass on a 2,000-step scale is not. For a nonnormal chain use a mixing estimate or sensitivity experiment instead of relying only on a subdominant eigenvalue.

### 4.1.3 Solve the isolated components

In an illustrative isolation, return each removed row's exit mass to its own diagonal: Bᵢ = Pᵢᵢ + diag(row exits). This makes every Bᵢ stochastic without running a second process to replenish mass. Solve vᵢBᵢ = vᵢ. This reflection is an approximation for the conditional distribution; exact stochastic complementation generally redistributes return mass across multiple sites.

Example: within group A, transition from cold to warm with probability 0.30 and the reverse with 0.10; the reflected solution is (0.25, 0.75). For group B with probabilities 0.20 and 0.20 it is (0.50, 0.50).

### 4.1.4 Average exit flux and unfold the answer

Set coarse Hᵢⱼ = vᵢPᵢⱼ1, including the diagonal. Suppose only A-warm can jump to B (probability 0.008), and only B-cold can jump back (0.004). The effective jumps are 0.006 and 0.002, so α is (0.25, 0.75). The unfolded vector is (0.0625, 0.1875, 0.375, 0.375). Entries must sum to one, but this alone doesn't establish stationarity.

### 4.1.5 Turn the reduction into a checkable procedure

Find blocks, normalize isolated solves, assemble coarse flux, solve the little stationary problem, and multiply masses by conditional distributions. Finally calculate π̂P−π̂ in original coordinates. Repeat with a better partition or compare against an exact smaller benchmark. A small residual is necessary, but a near-reducible chain can convert a very small flux error into a large relative error in a rare regime.

## 4.2 Iteration with boundary information

Takahashi's method iterates aggregation and disaggregation instead of freezing the local profiles. Its fixed-point equations use the full original P; no deletion of interactions is needed. Think of it as a block numerical method targeting the original stationary solution, not as a different probabilistic model.

### 4.2.1 Combine the coarse and fine balance equations

For stationarity, πᵢ(I−Pᵢᵢ) = Σⱼ₍ⱼ≠ᵢ₎πⱼPⱼᵢ. The right-hand side tells the block exactly where other blocks send probability. Summing that equality across states equates incoming and outgoing block flux. The coarse problem uses only these sums, but the fine problem needs the shape of the incoming vector.

### 4.2.2 Decide when the extra iterations pay for themselves

Use sparse block solves if individual blocks are tractable and global direct elimination would fill in many zeros. If the chain is reducible, identify communicating classes and specify initial-class absorption as needed rather than calling an arbitrary normalized fixed point the unique answer. Weak boundary flow can make block masses delicate, even when each conditional shape is well conditioned.

### 4.2.3 Iterate, normalize, and monitor stationarity

Start with a normalized conditional guess per group. Recompute the coarse transition matrix and its masses, form current fine inflows, and update the local conditional vectors. Implementations may sweep blocks as information becomes available or damp a troublesome iteration. Near a fixed point check coarse balance, the global stationarity residual, and the performance measures of interest, not merely that one norm changed little.

### 4.2.4 Work through a nonuniform boundary

Continue the two-group example, with cross-regime moves arriving in the destination's cold state. The four-state old estimate balances aggregate A→B and B→A flows at 0.0015 per step. However, that flux arrives at a cold state and leaves A through its warm state: it changes the actual internal occupancies. This is precisely what the one-pass solution misses.

#### 4.2.4.1 Refresh the aggregate model

Using current conditional profiles, compute A→B as 0.008 vᴬ(warm) and B→A as 0.004 vᴮ(cold). Do not multiply by a block mass while constructing an element of H: H is a conditional transition matrix. Multiply by the resulting α only when recovering the physical flux.

#### 4.2.4.2 Resolve the conditional profiles

Use the estimated incoming flux vector in the block balance equation, solve for the mass within each state, and normalize to obtain the next profile. At equilibrium the A-warm equation gives 0.30π(A-cold) = 0.108π(A-warm), so the exact conditional warm fraction becomes 0.30/(0.30+0.108) ≈ 0.7353, not 0.75. For B, both arrival and exit of external flux are at the cold state, so the conditional 0.5/0.5 profile is exact in this example.

### 4.2.5 Compare against the uncompressed equations

**Q.** If the stationary block masses agree to six digits, can you trust a reward charged only to a single microstate? **A.** No. Equal block masses do not constrain the internal split; evaluate that state's conditional weight or validate the full reward directly. Macroscopic service metrics often tolerate group averaging more than detailed per-state availability metrics.
