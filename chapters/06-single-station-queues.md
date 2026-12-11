# 6. Pick a single-station model that fits the workload

A station is a service facility, not necessarily one worker. Before using a formula, decide where service starts, which jobs count as admitted, what happens when capacity is exhausted, and whether clock-time or arrival-epoch averages are needed. [Publisher chapter](https://doi.org/10.1002/0471200581.ch6).

## 6.1 Decode the queue specification

A/S/m/K/N/D describes interarrivals, service requirements, number of servers, whole-system capacity, source population, and service discipline. M denotes memorylessness, D deterministic times, GI independent identically distributed general interarrivals, and G a general time distribution with assumptions specified separately. If K=8 and m=3, capacity includes service: at most 5 jobs can wait.

## 6.2 Choose the measure and its population

Let X be admitted throughput, L mean population in station including service, and Lq mean waiting population. Then L = XR and Lq = XW for stable, consistently defined cohorts. A station offered 100 requests/s and admitting 75 requests/s with L=3 has mean response 40 ms for admitted jobs, not 30 ms. Track dropped requests separately and do not mix throughput with attempted arrival intensity.

## 6.3 Derive a baseline for one exponential server

For λ<μ, local flux balance yields π(n)=(1−ρ)ρⁿ, ρ=λ/μ. Then R=1/(μ−λ); queueing cancels the intuition that doubling independent resources always halves end-to-end response. At 9 jobs/s into a 10 jobs/s server, R=1 s; increasing μ to 11 cuts R to 0.5 s. The mean service falls only from 100 to about 91 ms.

## 6.4 Model a delay station with unlimited concurrent service

State n loses customers at total rate nμ, so mean occupancy is λ/μ and the stationary distribution is Poisson. A delay center can represent independent network propagation; it cannot represent a shared link where increasing occupancy reduces each job's bandwidth. There is no wait for a worker: response equals mean service 1/μ.

## 6.5 Pool several identical exponential servers

With m servers the death rate is min(n,m)μ. For offered traffic a=λ/μ and utilization a/m<1, weights through n=m are aⁿ/n!, with geometric ratio a/m thereafter. The normalized mass for n≥m is Erlang C, the probability an arriving job must wait with infinitely many waiting slots. Mean queue wait is that probability divided by mμ−λ. It is not the probability an arrival is lost.

## 6.6 Put a ceiling on the station population

In M/M/1/K, retain weights ρⁿ up to K. For ρ=1 the weights are equal, giving blocking 1/(K+1). Poisson arrivals see these proportions, so throughput is λ(1−π(K)). Even λ≥μ gives a finite stationary chain; it does not make losses acceptable. For λ=μ=10 and K=4, blocking is 20%, admitted throughput is 8/s, and L=2 gives mean admitted response 250 ms.

## 6.7 Let the source population limit arrivals

With N independently operating machines and k broken, the next failure rate is (N−k)λ, while repair capacity may be min(k,m)μ. Sample failure arrivals see a population biased toward states with more functioning machines; naïvely using PASTA on the state-dependent aggregate failure stream is wrong. Use this model for repair staff allocation rather than an external-arrival formula with a fixed Nλ.

## 6.8 Move work around a closed tandem

With N circulating jobs and two load-independent exponential stations, the state can be just n at station one, leaving N−n at station two. From an interior state the two changes are triggered by the two service rates, in opposite directions. For rates 2 and 4 with N=2, masses for n=0,1,2 are proportional to 1,2,4. Throughput is 2·(6/7)=12/7 cycles/s despite the faster station's rate of 4/s.

## 6.9 Measure the second service moment

For FCFS M/G/1 with Poisson arrivals and ρ=λE[S]<1, mean waiting is λE[S²]/[2(1−ρ)]. Two services of mean 10 ms, one constant and one exponential, yield waiting means 20 and 40 ms at 80 jobs/s. A heavy-tailed service can have finite utilization and infinite mean wait if E[S²] diverges. Estimate variability for the metric in question instead of inferring it from CPU utilization.

## 6.10 Embed a clock at renewal arrivals

In GI/M/1, general renewal interarrival intervals make the count process alone insufficient in continuous time, but observing immediately before arrivals gives a useful Markov chain because service is exponential. Use the transform of interarrival A: the geometric parameter σ is the root below one of σ = E[exp(−μ(1−σ)A)] under stability. The endpoint 1 also solves the equation and is not the stable solution. PASTA does not apply to a renewal arrival process in general.

## 6.11 Extend arrival embedding to several workers

In GI/M/m, service completions in a gap depend on occupancy because the death rate changes from mμ to nμ when n falls below m. Build gap transitions using a pure-death process mixed over the interarrival law. Approximating all gaps by fixed-rate mμ can predict more completions than there are jobs and misestimate idle capacity.

## 6.12 Use a waiting-time recursion when both clocks are general

At FCFS arrivals, Lindley's recursion is Wₙ₊₁=max(0,Wₙ+Sₙ−Aₙ), where Aₙ is the gap until the next arrival. For initial wait 0, service times 4 and 1 and gaps 2 and 5, the next waits are 2 and 0. The reset at zero prevents earlier idle supply from paying for a future burst. Use the full distributions for trace replay or a justified moment approximation for planning, not as an exact general closed form.

## 6.13 Approximate Poisson input and general work across many servers

There is no general Erlang C substitution for M/G/m. Some mean-wait approximations rescale exponential-server results by service variability; use them for a rough mean, validate against simulated or measured tails, and state the load range. For identical batching jobs with occasional long pauses, rare residual services can dominate SLA misses without dramatically changing the mean.

## 6.14 Account for variability on both sides

GI/G/m often needs explicit bounded estimates or simulation using a vector of residual server workloads. For common FCFS, assign arrivals to the server with earliest predicted availability, process in arrival order, and do not treat that vector as m independent GI/G/1 queues. Check simultaneous arrival bursts if the intended arrival stream is not actually renewal.

## 6.15 Queue with class priorities

A scheduling rule decides whose wait is reduced, not how much work exists. Define classes, ties, queue order within class, whether work can be interrupted, and the cost of interruption before using any class-specific formula.

### 6.15.1 Respect the current service in nonpreemptive priority

A high-priority job may move ahead of queued low-priority jobs but cannot interrupt one already running. For strict nonpreemptive M/G/1 with FCFS within priority classes, let ρᵢ=λᵢE[Sᵢ] and W₀=ΣλᵢE[Sᵢ²]/2. Priority rank k (1 highest) has mean Wq,k = W₀/[(1−Σᵢ≤ₖρᵢ)(1−Σᵢ<ₖρᵢ)]. The best class still inherits current residual service through W₀.

### 6.15.2 Preserve the work-weighted mean constraint

Kleinrock's conservation law for appropriate work-conserving nonpreemptive M/G/1 disciplines gives Σρᵢ Wq,i = [ρ/(1−ρ)]W₀. The weighting is by offered work, not request count. With loads (0.2,0.4) and W₀=0.3 s, class queue delays under this strict priority are 0.375 and 0.9375 s; their weighted sum is 0.45 s. Priority did not erase waiting; it redistributed it.

### 6.15.3 Distinguish resumed work from restarted work

Preemptive resume preserves completed service. Preemptive repeat discards some or all previous progress; its effective workload and stability may change. At time 4 a long job with one millisecond left can relinquish a device and recover that millisecond under resume, but not if the implementation restarts its entire transaction. For a preemptive-resume top class, lower classes do not affect its delay when interruption is free.

### 6.15.4 Include aging or other changing priorities

A priority score such as base+aging_rate×wait can eventually favor old low-class requests. The next eligible job now depends on ages and queued composition, not only lengths or class counts. Test schedules with a persistent high-class stream to confirm the latency/fairness tradeoff; bounded-wait guarantees need more than showing one finite example.

## 6.16 Distinguish workers with different service rates

If only the fast worker is busy versus only the slow worker, both states have n=1 but their completion rates differ. A count-only model discards information at low occupancy. Dispatch policy matters whenever multiple workers are idle and their performances differ.

### 6.16.1 Build a rough equivalent station

A total saturated service rate Σμᵢ predicts high-load capacity with all workers busy, but replacing them with m identical μ̄ workers may mispredict waiting and utilization at low load. Example: workers at 10/s and 2/s dispatch fast-first at empty. A lone job sees 100 ms mean, not the 167 ms of an identical 6/s approximation.

### 6.16.2 Keep enough state for an exact model

Use a busy set B and a waiting count n. When n>0 there are no idle workers in a work-conserving model; when n=0 keep track of exactly which workers are busy. Write rate balance using that actual rule. A deterministic dispatch rule and exponential clocks make this a CTMC.

#### 6.16.2.1 Exclude waiting slots to analyze loss

For a finite loss station enumerate subsets B. Arrivals choose an idle worker, completions clear the corresponding bit, and blocked attempts do not change the state. If external arrivals are Poisson, blocking is the stationary mass of the full subset. The identical-worker result Erlang B follows from symmetry; a generic asymmetric fast-first policy need not give those same occupancy weights.

#### 6.16.2.2 Attach the infinite waiting tail

Above the all-busy boundary, arrivals increase the queue and departures, at total rate Σμᵢ, reduce it. For a stable model the tail ratio is λ/Σμᵢ; stationary normalizing mass from it is a geometric sum. Waiting measures depend both on this ratio and on how often the process reaches the all-busy boundary.

### 6.16.3 Work an exact two-worker boundary

Let fast and slow rates be 6/s and 2/s; arrival rate 3/s goes fast first when empty. With a waiting room, let P(0), P(F), P(S), P(FS) represent zero queued jobs. The single-worker equations are 9P(F)=3P(0)+2P(FS) and 5P(S)=6P(FS). Boundary flux between states with fewer than two and at least two jobs gives 8P(FS)=3[P(F)+P(S)]. This gives P(FS)=15P(0)/56; normalizing the four terms and the tail of ratio 3/8 gives P(0)=7/15, P(FS)=1/8 and P(wait)=1/5. Markov state selection matters more here than memorizing a formula.

## 6.17 Serve in groups rather than one job at a time

A bulk server can release several waiting jobs on one completion, so transitions can skip states. Specify maximum batch size, minimum launch condition, and whether jobs that arrive after launch can join. A server that clears up to four jobs at completion with saturated mean service 0.25 s has saturated capacity 16 jobs/s, but raising the minimum batch size from one to four introduces formation delay at low load. **Q.** Is a stable mean input of 3 jobs/s sufficient to guarantee low latency with batch-of-four starts? **A.** No. Even from an idle empty system the first job waits for three more arrivals; at Poisson rate 3/s that wait has mean 1 s before service begins.
