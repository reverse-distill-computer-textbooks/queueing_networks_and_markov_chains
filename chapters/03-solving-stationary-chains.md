# 3. Stationary Markov-chain solvers

A stationary solution is a normalized null vector of a generator (or left eigenvector of a transition matrix). Choose the solver by the available structure and required metric accuracy.

## 3.1 Exploit neighboring transitions

Birth–death adjacent flows balance: πᵢ₊₁/πᵢ=λᵢ/μᵢ₊₁. A capacity-two queue with rates 2/s and 3/s has unnormalized weights 1,2/3,4/9, giving 9/19,6/19,4/19. For an infinite system the sum must converge.

## 3.2 Exploit staircase zeros in queue recurrences

An embedded queue chain may jump up by many jobs but down by at most one in one step. The Hessenberg staircase of zeros lets one solve a boundary recurrence instead of treating the problem as dense. Check the orientation when switching between row and column conventions.

### 3.2.1 Embedding non-exponential service at departures

In M/G/1, the next post-departure count is max(n−1,0)+A, where A is the number of arrivals during service. Given service time t, A is Poisson(λt); mix over t before solving. For fixed service 2 ms and arrivals 0.25/ms, P(A=0)=exp(−0.5)≈0.607. Do not identify embedded and time-average distributions without an argument.

### 3.2.2 Unavailable is not the same as idle

A server on vacation can leave work waiting while doing none. With repeated vacations whenever the queue is empty, an arrival may find the server absent; with a single vacation then idle waiting, it may find the server ready. Equal vacation durations do not imply equal delay.

#### 3.2.2.1 Polling queues with a shared server

In a cyclic polling model a visit follows a switchover. Gated service leaves arrivals during a visit for the next cycle; exhaustive service can see those arrivals in the same visit. Polled order, switching times and visit rules are independent model inputs.

#### 3.2.2.2 Use cycle rewards for time averages

Choose departure or visit-boundary epochs for a manageable chain; add phase when it affects transitions. Compute cumulative occupancy per cycle divided by cycle time in regenerative cases. Conditional on seeing a deterministic 8-ms switchover at a uniformly sampled instant, the expected residual is 4 ms.

## 3.3 Direct algebra on finite chains

Replace one redundant balance equation with normalization, assuming a unique stationary vector. Test the result against the original equations, not just the modified system. With multiple closed classes, the equations alone do not specify their weights.

### 3.3.1 Apply pivoted elimination

Pivot when solving the transposed balance equations to avoid division by a tiny candidate. General dense elimination takes cubic work and quadratic storage; a sparse start can gain fill depending on order. Compare memory, residuals and metrics when changing ordering.

### 3.3.2 Eliminate states by redirecting transitions

Grassmann-style reduction removes state k and redirects DTMC mass from i through k to j by adding PᵢₖPₖⱼ/(1−Pₖₖ). With Pₖₖ=0.75, Pₖⱼ=0.15 and Pᵢₖ=0.20 the increment is 0.12. Reconstruct the removed probability from its balance equation and renormalize. Use this only when the eliminated state can leave for the reduced set.

## 3.4 Trade a factorization for repeated sparse sweeps

Store only active transitions and perform local corrections. Numerical convergence depends on how the update moves probability between regions and whether the operator has very slow modes. Validate the desired reward, not only a global residual.

### 3.4.1 Diagnosing convergence

For linear fixed-point iteration xₖ₊₁=Mxₖ+c, spectral radius ρ(M)<1 is equivalent to convergence to a unique fixed point from every start. A stochastic power iteration has an invariant probability-mass mode; ask whether all nonstationary components in the normalized space decay.

### 3.4.2 Propagate a probability vector repeatedly

For finite irreducible aperiodic P, α←αP converges to π. A deterministic two-state switch alternates forever; (I+P)/2 retains π but removes periodicity. CTMC uniformization is another way to construct a stochastic iteration, though excessive rates can slow convergence.

### 3.4.3 Calculate each coordinate from last iteration

Jacobi uses old values for the off-diagonal terms. Solve 4x+y=5 and x+4y=5 from zero: (1.25,1.25), then (0.9375,0.9375), approaching (1,1). Independent coordinate updates parallelize well but are not universally convergent.

### 3.4.4 Reuse each correction as soon as computed

Gauss–Seidel updates x then uses the new x to update y. In the preceding example its first sweep gives (1.25,0.9375). Ordering changes dependencies and can affect both convergence and available parallelism.

### 3.4.5 Damp or extrapolate a correction

Replace a Gauss–Seidel candidate ĝ by x_new=x_old+ω(ĝ−x_old). ω=1 recovers the original update, less than 1 damps it, greater than 1 extrapolates. A stronger update can hurt convergence or stability if the matrix is poorly suited to the parameter.

#### 3.4.5.1 Select the relaxation parameter experimentally

Compare residual reduction per unit of work from the same start. The classic condition 0<ω<2 for SOR on symmetric positive definite systems does not apply to arbitrary normalized balance formulations.

#### 3.4.5.2 Decide when a sweep is good enough

Check πQ or πP−π, total mass, negative entries and change in the target reward. Slow inter-region flow can leave updates almost unchanged long before convergence; compare starts or an independent method.

#### 3.4.5.3 Represent tiny probabilities without losing information

Products of many transition ratios may underflow. Use rescaled recurrence or log weights with log-sum-exp before normalizing. Do not assume a computed zero is mathematically unreachable, or clip negative iterates to hide failure.

#### 3.4.5.4 Report bounds and diagnostics with the result

Initialize, sweep in a recorded order, check normalized balance at intervals, and give the solver a tolerance plus hard work limit. Return convergence status. A vector that reaches the budget with an unacceptable residual is a partial result, not a solved chain.

## 3.5 Compare methods at the same accuracy

Report common state size, edge count, solver ordering, workspace, runtime and error metrics. A solver that needs fewer sweeps may still cost more if each sweep is much more expensive; sparse structure can make specialized recurrence the right choice.

### 3.5.1 Use cases that expose slow modes

Start with a birth–death model with known answers and a two-region chain with rare crossings. Measure a reward supported on one region, not just overall mass. A method that passes the simple case may stop prematurely on the second.

## Self-check

**Q.** A unit-mass power-iteration vector depends on which side of a rare transition the run began. Is normalization enough?

**A.** No. Inter-region mass may still be badly wrong. Check a metric sensitive to the split, compute balance residual relative to the crossing rates, and compare with a structural or direct solve.
