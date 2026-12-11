# 1. Probability and measurement for performance models

Queueing models are not just averages with an arrival rate attached. Decide which randomness drives the engineering decision: workload mix, variation within a class, or dependence between consecutive requests. This chapter builds the probability vocabulary and checks whether the inputs can be estimated from the data one actually has.

## 1.1 Why model a running system?

A model isolates a bottleneck and makes an off-line counterfactual possible. If utilization is high because every request visits the same storage server three times, reducing one visit changes the service demand; adding unrelated CPU capacity does not. Start with measured arrivals, visits, busy time, and scheduling semantics. Check model output against at least one operating point not used for calibration.

## 1.2 Probability and statistical tools

Probability maps a proposed model to a distribution of observations. Statistics works in the opposite direction: use observations to constrain plausible model parameters. Neither step alone establishes whether an independent, stationary model fits a trace.

### 1.2.1 Representing uncertain measurements

Let X map each outcome to a real-valued quantity. Its CDF F(x)=P(X≤x) works for point masses, densities, and mixtures; E[X] summarizes location when finite but hides distribution shape. Model input and output variables separately, e.g. required CPU service and total response.

#### 1.2.1.1 Count-valued outcomes

A PMF p(k)≥0 sums to one. An incoming request that retries once with probability 0.05 has attempts A with P(A=1)=0.95, P(A=2)=0.05, E[A]=1.05 and Var(A)=0.0475. The workload grows 5% only if the extra attempt has the same per-attempt resource demand.

#### 1.2.1.2 Measurements along a continuum

For a density f, integrate over intervals; the density at one time is not a probability. An exponential duration with mean 4 ms has P(X>8 ms)=exp(−2)≈0.1353. A timeout can create a point mass in the observed duration even when uncensored durations have a density.

### 1.2.2 Analyzing several quantities together

For throughput and latency or for queue lengths at two stations, the joint distribution is the relevant object. Marginalize a joint PMF by summing over the unwanted coordinate. Distinct service times within a request may still share a hidden class, so separate marginals do not tell the whole story.

#### 1.2.2.1 When multiplying probabilities is justified

Independence means the joint equals the product for all measurable event pairs, not just zero correlation. For independent component faults with probabilities 0.01 and 0.02, both happen with probability 0.0002. Shared cooling or power can invalidate that multiplication.

#### 1.2.2.2 Updating a distribution with context

P(A|B)=P(A∩B)/P(B) for P(B)>0. If a class is 20% of requests and times out 10% of the time, its share among all request-timeout pairs is 2%. If all timeouts total 3%, that class accounts for two thirds of timeouts. The inverse conditional answers a different capacity question.

#### 1.2.2.3 Moment and variance identities

E[X+Y]=E[X]+E[Y] without independence; Var(X+Y)=Var(X)+Var(Y)+2Cov(X,Y). If two serial steps each have variance 4 ms² and covariance 3 ms², total variance is 14 ms² rather than 8. Substituting class means into a second moment ignores within-class variation.

#### 1.2.2.4 When sums look approximately Gaussian

For IID samples with finite positive variance, √n(X̄−μ)/σ tends in distribution to standard normal. This explains uncertainty estimates for averages, not why individual latencies are Gaussian. Samples collected immediately after one another in a queue are often correlated; use independent replications or justify a dependence-aware method.

### 1.2.3 Converting sums and recurrences into products

A transform encodes a distribution in a function. Independent sums turn into products because the expectation factors. This is useful when solving queue balance recurrences or taking convolutions of service stages. Always check the transform is normalized at its natural origin.

#### 1.2.3.1 Generating counts

For nonnegative integer N use G(z)=E[zᴺ]. Then G(1)=1, G′(1⁻)=E[N] when finite. One possible retry gives G(z)=0.95z+0.05z²; two independent such requests give G(z)², whose z⁴ coefficient 0.0025 is the chance both retry.

#### 1.2.3.2 Transforming durations

For X≥0, L(s)=E[e^(−sX)]. Independent exponential stages of rates 2 and 3 per millisecond have total transform 6/[(s+2)(s+3)]. At s=0 it is 1, and −L′(0)=1/2+1/3 ms. Time transforms with atoms should be taken as expectations, not density integrals alone.

### 1.2.4 Estimating inputs rather than guessing them

Choose a family whose structure fits the data collection mechanism, then estimate parameters conditional on that choice. Record the clock resolution, truncation, censoring, and whether events were sampled uniformly in time or per completion. A fitted number with the wrong sampling model can be more misleading than a rough bound.

#### 1.2.4.1 Matching sample moments

Set model moments equal to their empirical versions and solve. For exponentially modeled durations with sample mean 2 ms, λ̂=0.5 per ms. A two-moment fit is impossible for a one-parameter exponential when the sample mean and standard deviation differ; inspect that failure rather than silently discarding a moment.

#### 1.2.4.2 Using the full observed likelihood

For independent uncensored exponential observations the likelihood is λⁿ exp(−λΣtᵢ); maximizing gives λ̂=n/Σtᵢ. With right censoring, each censored duration contributes a survival term instead of a density. With three completions and 10 ms total exposure, the estimate is 0.3/ms, not the reciprocal of the completed-only mean.

#### 1.2.4.3 Quantifying estimation error

A confidence interval is a procedure whose repeated-sampling coverage is controlled under its assumptions. For nine independent normal-like replicate means with mean 12 ms and standard deviation 3 ms, a t interval uses standard error 1 ms and multiplier ≈2.306 at 95%, giving [9.694,14.306] ms. This does not cover 95% of individual requests.

### 1.2.5 Reasoning about sorted samples

The maximum of n IID variables has CDF F(x)ⁿ. A barrier waiting for ten identical independent tasks whose individual p99 is t meets that time with probability 0.99¹⁰≈0.904, not 0.99. Dependence and finite-sample jitter matter when inferring tail latency.

### 1.2.6 From stage distributions to a total

For independent counts X and Y, P(X+Y=k)=Σᵢ P(X=i)P(Y=k−i); integrate instead for densities. Two independent Bernoulli(0.1) stall indicators give total stalls of 0,1,2 with probabilities 0.81,0.18,0.01. Expected stalls 0.2 still holds if they share an environment, but these three probabilities need not.

## Self-check

**Q.** A 100-request sample includes 90 fast and 10 explicitly speed-limited responses. Should one fit a single exponential from their pooled mean?

**A.** Not without testing the fit for the quantity of interest. The slow class contributes disproportionately to second moments and tails. Stratify, retain the workload fractions, and validate the resulting mix and times against another sample.
