# 7. Connecting service stations

A routing edge means a completed visit can create another visit, not necessarily another external job. This simple distinction changes both accounting and stability. A request that visits the CPU three times and storage once consumes three services at one node but earns only one system completion. This chapter separates what follows from conservation alone from what requires a special stationary distribution.

## 7.1 Building blocks and notation

Describe a station with its discipline, rate law, and queue capacity; then describe traffic through an external-arrival vector and a routing matrix. Write Pᵢⱼ for the probability a job goes to j after completing service at i. An open row can sum to less than 1; the deficit is the probability of exiting. In a closed network the rows sum to 1 within each communicating population, and the workload specification includes population, not an external arrival rate.

### 7.1.1 One job class

For an open one-class network, λⱼ = eⱼ + ΣᵢλᵢPᵢⱼ. With 6 external jobs/s at A, all A completions routed to B, and B returning half its completions to A, the equations are λ_A = 6 + 0.5λ_B and λ_B = λ_A; both stations receive 12 visits/s. Use this computation before comparing rates with capacity. In a closed one-class model solve the homogeneous visit equations V = VP and choose a scale, such as one reference-station visit per system cycle.

### 7.1.2 Multiple job classes

Use a class–station pair as the routing state. A completion may move a job from (station A, parse) to (station B, write), so counting class transitions separately from node transitions can lose the relationship between workload and service. Closed populations are conserved per **chain**, which can contain several class labels when customers change class. Interactive and batch jobs can also belong to different chains despite sharing the same CPU.

## 7.2 Metrics that still compose

Match every quantity to its boundary and units: visits/s × seconds/visit = mean visits present. For system-level response, count system exits, not internal visit completions. Sojourn and waiting are not interchangeable; waiting excludes service only if the underlying discipline supports a meaningful decomposition.

### 7.2.1 One-class performance bookkeeping

Normalize Vᵢ to visits per completed cycle and write Dᵢ = VᵢSᵢ. At a single server, Uᵢ = XDᵢ; at a load-independent station R per cycle adds as ΣᵢVᵢRᵢ if each phase contributes serially. In the A/B example, B with service rate 15 visits/s has utilization 12/15 = 0.8, not 6/15 = 0.4. A throughput rate at a resource is local unless divided by its visit ratio.

### 7.2.2 Per-class and per-chain accounting

For class r, station occupancy satisfies Lᵢᵣ = XᵢᵣRᵢᵣ under steady-state flow. When a class label changes within the cycle, combine its contribution into the enclosing chain before normalizing by system completions. A single CPU serving 2 interactive visits/s at 20 ms/visit and 8 batch visits/s at 80 ms/visit is 0.04 + 0.64 = 0.68 busy; the arithmetic mean of the two service durations times total visits gives the wrong result.

## 7.3 Where stationary weights factor

A product form is a statement about the joint stationary state expressed through local factors and, if needed, a normalization constraint. It is not a claim that departures and downstream arrivals are independent sample paths. Before using product form, verify routing, discipline, class behavior, and population assumptions. A blocking edge is especially important: it changes the service and routing interaction, not only the traffic totals.

### 7.3.1 Checking full-state flows

For generator Q, solve πQ = 0 and Σπ = 1. Each component says total flow into a complete state equals total flow out. On a small model, tag each transition and check residuals explicitly; for a large model, this approach is expensive because the count of complete states can grow combinatorially. For a bounded two-node system, include routing-induced transitions that simultaneously decrement one queue and increment the other.

### 7.3.2 More structured balance equations

A local or partial balance argument groups inflows and outflows by a meaningful transition type, such as arrival to a given class at a station. This can suffice to establish global balance without identifying one reversed edge for every forward edge. Detailed balance π(x)q(x,y) = π(y)q(y,x) is stronger. A directed cycle has a uniform stationary law when all rates match, but it does not satisfy detailed balance because the reverse transitions are absent.

### 7.3.3 Local factors and the global constraint

Weights can be arranged as π(n) ∝ ∏ᵢfᵢ(nᵢ). In an open network this may normalize separately at each station and give independence at one instant. For a closed population, retaining only Σnᵢ = N couples occupancies even when the weights factor. At N = 1, job presence at A rules out presence at B; factorized weights plainly do not imply independence there.

### 7.3.4 Open exponential routing networks

For a standard open Jackson network with external Poisson input, Markov routing, and stable single-server exponential nodes, solve the traffic equations first, then use πᵢ(n) = (1−ρᵢ)ρᵢⁿ, where ρᵢ = λᵢ/μᵢ < 1. Thus in the example, an exponential B node has E[N_B] = 4 and mean residence 4/12 = 1/3 s per visit. Do not assume the complete process of arrivals at a feedback station is Poisson just because this marginal has the same geometric form.

### 7.3.5 Fixed-population exponential routing networks

For a closed Gordon–Newell network with exponential single servers, weight a feasible state by ∏ᵢ(Vᵢ/μᵢ)ⁿⁱ and normalize over the conserved total. In a two-node cycle with equal visit counts and demands 2 and 1, at N = 2 the weights for n_A = 0, 1, 2 are 1, 2, 4. Then P(A busy) = 6/7, cycle throughput at A is (6/7)/2 = 3/7, and E[N_A] = 10/7. Fractional throughput follows from probability, not fractional jobs in a state.

### 7.3.6 Multiple disciplines under a product form

BCMP extends the range of admissible stations and class routes, but not to arbitrary configurations. Keep a table of node types, class-dependent means where allowed, class changes, and fixed chain populations. This prevents a common modeling error: using the more permissive service-time assumptions of a processor-sharing node for a shared FCFS service queue.

#### 7.3.6.1 Chains versus instantaneous classes

A class identifies how a job currently behaves. A chain identifies the cycle or conserved population across possible class changes. If jobs cycle between CPU state “interactive compute” and delay state “interactive think,” the number in each class changes; their sum does not. Do not hold both class counts fixed in the normalization.

#### 7.3.6.2 Conditions and practical checks

The classical admissible node types are FCFS with the prescribed common exponential service law across job classes, processor sharing, infinite servers, and preemptive-resume last-come-first-served, with service assumptions as in the theorem. At the latter node types, qualified general service distributions can give insensitivity to more than the mean for certain stationary quantities; that is not insensitivity of all tail or temporal quantities. Check that the proposed discipline represents the implementation, not merely that it makes the math easy.

**Self-check.** A class of jobs revisits an I/O server geometrically. Does the visit equation prove its I/O waiting time equals the M/M/1 prediction? **Answer:** No. The equation predicts visits per unit time under flow conservation. A corresponding waiting-time formula needs an independently justified stochastic model.
