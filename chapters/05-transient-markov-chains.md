# 5. Predict Markov-chain behavior before equilibrium

A system restarted empty at time zero and a system observed in steady state need not meet the same deadline. For a finite continuous-time chain use a row initial distribution p₀, generator Q, and p(t) = p₀ exp(Qt). Off-diagonal entries denote rates, each row sums to zero, and the diagonal is fixed by the row's off-diagonal total. [Publisher chapter](https://doi.org/10.1002/0471200581.ch5) · [Transient CTMC lab](../start.md#transient-ctmc-lab).

## 5.1 Exact equations and controllable numerical error

“Exact” here describes the equation or model, not floating-point arithmetic. Prefer closed forms when they exist as independent checks on numerical results. Distinguish a snapshot probability pᵢ(t), the fraction of a time interval spent in a state, and the probability of having hit a state at least once. They answer different operational questions.

### 5.1.1 A chain with forward moves only

With a constant rate λ from each count n to n+1, the count from zero has probability exp(−λt)(λt)ⁿ/n!. If rates depend on n the increments are generally not Poisson. For example, with rate 3/h before the first completion and 1/h once throttled, the probability of no completion by 30 min is exp(−1.5); that fact gives no Poisson model for the whole completion count.

### 5.1.2 Derive a two-state check

For up→down failure rate λ and down→up repair μ, set u(t) = P(up at t). Then u′ = μ−(λ+μ)u and u(t) = μ/(λ+μ) + [u(0)−μ/(λ+μ)] exp(−(λ+μ)t). With λ = 0.2/h, μ = 0.8/h, and u(0)=1, the chance of being down after one hour is roughly 0.1264, not the stationary 0.2. Being down at that instant also differs from “at least one failure by that time,” which is 1−exp(−0.2).

### 5.1.3 Take a Laplace transform to solve coupled equations

For row vectors, integration by parts gives p̃(s)(sI−Q) = p₀. Rational transforms in small models may be inverted by partial fractions. Use this representation to understand poles and moments or to validate symbolic solutions. Direct inversion may be ill conditioned; a numerical routine does not need to construct the inverse explicitly.

### 5.1.4 Replace continuous jumps with a Poisson clock

Set ν at least as large as every exit rate and define P = I + Q/ν for ν > 0. At each tick of a homogeneous clock with rate ν, use P for the next state; diagonal entries are virtual jumps. The resulting off-diagonal intensity is ν Pᵢⱼ = Qᵢⱼ. Sparse matrix-vector multiplications replace dense matrix exponentiation.

#### 5.1.4.1 Inspect a distribution at a clock time

Use p(t) = Σₖ wₖ(t) p₀Pᵏ with Poisson weights wₖ(t), mean νt. Truncating missing terms discards exactly the tail probability in exact arithmetic before renormalization; if state rewards are in [0,M], their missing expected value is bounded by M times omitted mass. When ν = 0 and Q = 0, return p₀ unchanged instead of dividing by zero.

#### 5.1.4.2 Address stiffness explicitly

A large ratio between fastest exit and relevant observation rate makes νt huge even when slow components barely move. Starting with exp(−νt) can underflow. Stable weights around the Poisson mode prevent this failure, but do not by themselves remove repeated matrix-vector work. Segmenting t stabilizes weights and permits an additive error budget because stochastic propagation is nonexpansive in L1. It may still be slow; use a steady-state detection criterion with justified error, a stiffness-aware solver, or a verified scale reduction if necessary.

#### 5.1.4.3 Integrate occupancy and rewards

Expected total reward for a state-rate vector r over [0,T] is (∫p(t)dt)r, not T·p(T)r. In the same series the integral of weight k is P(Pois(νT)>k)/ν: differentiating the upper tail with respect to T yields ν times weight k. For the two-state example, the expected down time over the first hour starting up is 0.2[1−(1−exp(−1))] hours, about 0.0736 h.

### 5.1.5 Choose a different numerical route where appropriate

If coarse modeling is inappropriate and the chain remains huge, compare methods by errors in the intended observable at the intended horizon. Use a small known chain to verify the row/column convention and a zero-rate case to check absorbing behavior.

#### 5.1.5.1 Integrate the forward ODE directly

Use p′ = pQ. Explicit Euler preserves nonnegative weights for step h ≤ 1/max exit, but is only first order. Higher-order or implicit integrators may outperform it especially when fast stable modes dictate h. Check mass, positivity within tolerance, and convergence under tighter solver tolerances.

#### 5.1.5.2 Decide what lumpability actually promises

If all states in the same block have equal total rates into each other block, the block process is Markov for every initial distribution (strong lumpability). Weak lumpability allows a Markov aggregate for certain compatible initial laws, but not arbitrary starting states. If one cache mode leaves a group instantly and another almost never does, merging the modes need not give an exponential macro holding time.

## 5.2 Reduce chains with fast and slow modes

Time-scale reduction is an approximation unless exact lumpability or an exact special identity applies. Decide whether short fast-scale transients are allowed to disappear. If studying a rare state reached only during the fast initial layer, even excellent agreement after that layer does not validate the reduced model for the original question.

### 5.2.1 Identify the fast generator and the slow perturbation

Write Q = Q_fast + Q_slow, with each summand a valid generator after assigning diagonals from its rates. Classify the recurrent classes of Q_fast and states transient under its dynamics. Verify a genuine separation in relaxation or absorption times, not just one large transition.

### 5.2.2 Collapse fast recurrent classes into settled modes

Find each class's stationary internal distribution eᵢ. Then average its slow jumps using eᵢ. For a region with fast internal rates 60→ and 20← per hour, weights are (0.25,0.75). If its slow exit rates are 0.02 and 0.10 per hour, the reduced exit rate is 0.08/h. Averaging the two rates unweighted would wrongly predict 0.06/h.

### 5.2.3 Route through fast transient states by absorption

When slow edges land in a state that rapidly passes to recurrent classes, replace the excursion by its fast absorption distribution. A fast decision state with exit rates 30 to A and 10 to B sends 3/4 of its incoming mass to A. For many transient states, with fast subgenerator T, solve (−T)H = R for absorption probabilities H into target classes; inspect that each row sums to one for eventual absorption.

### 5.2.4 Project initial probability through the fast layer

Add the initial mass in each recurrent class to the initial transient mass routed by H. An initial state stuck in the fast decision room in the previous example has projected macro mass (0.75,0.25) after the assumed instantaneous layer, not at physical time zero. Retain the original start if t lies in that layer.

### 5.2.5 Reconstruct state probabilities to the needed order

A macro answer is not a full microstate distribution. Reconstruct recurrent probabilities by conditional averaging; if transient occupancy matters, calculate an approximation that retains its finite sojourns or integrate the original model on the fast interval.

#### 5.2.5.1 Recover fast transient contributions

After the initial layer, given slow influx f into the fast transient block and holding its inflow approximately constant, solve zT + f = 0, or z = f(−T)⁻¹. This quasi-steady correction is small only if the residence times are short and the influx smooth. It must not be added on top of a normalized recurrent approximation and presented as exact probability without adjusting normalization.

#### 5.2.5.2 Restore the recurrent-state distribution

Allocate each macro mass αᵢ(t) to its microstates with eᵢ. If the reward is 1 only on a warm processing mode with conditional probability 0.75, assign a macro reward of 0.75. A regime-name proxy assigning reward 1 to the entire class overstates processing availability.

### 5.2.6 Apply reduction as a validation loop

Split rates, classify, compute class equilibria and fast absorption, form the macro generator, project p₀, solve forward, and then reconstruct or compute the desired reward. Check representative horizon points against full uniformization/ODE where possible, including a startup point and a long-time point. Vary the scale ratio to identify where the prediction fails.

### 5.2.7 Example: repair that resumes in a temporary mode

Consider fast boot diagnostics following a slow repair. If diagnostics routes to a normal mode with rate 90/h and to a degraded mode with rate 10/h, a repair arrival splits 90:10 in the reduced model. Suppose degraded mode incurs half capacity. **Q.** Can that approximation estimate delay due specifically to the diagnostics phase? **A.** Not unless you account for that phase separately: the reduced model removes its mean 1/100 h duration. It is for slower capacity evolution, not a diagnosis latency SLA.
