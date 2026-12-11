# 13. Turning system designs into checkable case studies

The case studies are examples of modeling choices, not interchangeable recipes. Identify the decision, define state and rewards, validate against a limit, and vary the parameters most likely to change the recommendation. The exercises here use synthetic values and do not reproduce historical workloads.

## 13.1 Use queueing networks when work visits multiple service centers

Begin with external jobs or a fixed population, then map each job’s visits and service demands. Ask what is lost when requests of distinct size, origin, and priority are pooled into a single class. Reintroduce distinctions only if they materially change a metric.

### 13.1.1 Model multiprocessor resource competition

Treat computation, memory, and interconnect demand as separately measurable. The same processor count can produce very different scaling if the architecture centralizes a shared component or sends work through independent queues.

#### 13.1.1.1 Find limits in tightly coupled shared resources

A four-core machine handling tasks with 2 ms CPU and 1 ms serial memory-system demand has raw CPU capacity 2,000 tasks/s but a 1,000 tasks/s serial memory bound. Increasing core count to eight changes the first bound, not the second. Use this bound as a sanity check before fitting a contention model.

#### 13.1.1.2 Track communication in loosely coupled resources

Model each compute island and link separately when message placement or skew matters. If worker A requests 200 remote transfers/s but a link accepts 150/s, workload balancing across compute does not make the link stable. Compare locality changes and faster transport using measured visits, not just a node count.

### 13.1.2 Separate client waiting, network visits and server demand

For interactive clients use a closed cycle with think time; for externally paced requests use a source independent of response. A pool of 120 clients at Z=0.9 s think and modeled R=0.3 s yields 100 cycles/s. The same number derived from an open load generator does not impose a cap on queue growth when service drops.

### 13.1.3 Map a communication path into stations and flows

The modeling task is performance accounting: identify which processing, transmission and buffering stages count toward the peer-visible response, and use a distinct class if their paths or demands differ materially. This method evaluates provisioned behavior without relying on any active traffic procedure.

#### 13.1.3.1 Define the communication system boundary

For an internal messaging service, instrument virtual ingress, validation and egress separately. If decode time is in the endpoint but also included in a measured link latency, modeling both adds it twice. Declare whether success means accepted, delivered, or acknowledged.

#### 13.1.3.2 Build a network from average visits

A synthetic endpoint validates each message once and does a second storage lookup for 30% of messages. At 100 completed messages/s the expected traffic at the lookup center is 130 visits/s, if every message uses one initial lookup. A trace with feedback bursts still requires correlation-aware analysis for tails.

#### 13.1.3.3 Determine parameters from work and unit conversions

A 4,000-byte frame requires 32,000 bits before overhead. At 8 Mb/s its nominal serialization is 4 ms; propagation and protocol processing must be accounted separately if measured. Server busy time per completed visit is service, not elapsed wall time across queue plus service.

#### 13.1.3.4 Interpret predictions as comparisons with assumptions

An interface at modeled utilization 0.75 may be safe for mean throughput but fail on short-window latency if arrivals cluster. Validate utilization and flow on traces first; compare high-percentile latency only when the model preserves variability and service order relevant to that quantile.

### 13.1.4 Account for operating-system service and waiting

A kernel case study can separate processor, paging, disk and synchronization activity. If one thread holds a lock while blocked for I/O, modeling both stations as independent queue visits may understate the waiting seen by other threads.

#### 13.1.4.1 Define workload cycles and resident state

For a system model choose the working population, think times or external input, loop routes, and what counts as active or resident. Two tasks each needing 5 ms CPU plus a 10 ms I/O wait need 15 ms elapsed in the no-queue case. Their service demand on CPU is still only 5 ms each.

#### 13.1.4.2 Locate the limiting station with measurements

If observed CPU busy fraction is 0.80 at 160 completions/s, demand is 5 ms per completion using consistent units and boundaries. Check residual work at window edges before trusting short-window ratios. Compare predicted occupancy per center with counts, not only end-to-end latency.

### 13.1.5 Represent production jobs and machines as a capacity network

Workstations, rework loops, transport and fixtures can each constrain flow. Decide whether release policy bounds work-in-process or whether new orders arrive independently. Finite buffers can introduce blocking relationships that a product-form approximation misses.

#### 13.1.5.1 Use an open model for externally paced releases

With 8 items/min released, visits 1.25 per item to inspection and service 5 s per visit, the inspection busy fraction is 10/12=0.833. A staffing change that shortens inspection time leaves the release stream fixed in this model; use admitted flow if orders can be refused.

#### 13.1.5.2 Use a closed model for a fixed pallet population

A plant with only six circulating carriers cannot queue an unlimited number of jobs. At 3 completions/min, Little’s law gives 2 minutes per circuit if all six are in the modeled loop. Increasing carriers may increase throughput until a bottleneck dominates, and thereafter mainly increases cycle time.

## 13.2 Use explicit Markov state when conditions change service

Keep the minimum state needed to predict the next-event law: occupancy, mode, active station, repair condition or arrival regime. Define rate matrices or probabilistic kernel and measures. When raw chain size grows too quickly, validate an aggregate approximation against small exact cases.

### 13.2.1 Choose state and reward for wafer fabrication

Separate machines that are operable, processing, in setup or waiting for maintenance if these differences drive future rates. An uptime indicator only gives availability; a reward scaled by active tools estimates instantaneous productive capacity. Model a batch as one job only if the question and rate units truly use batches.

### 13.2.2 Represent polling with a server position and switch delays

In a polling model, a label for the current station helps determine which queue receives service next. Specify gated, exhaustive or limited service up front. A deterministic 4 ms switch plus 6 ms service leaves at most 60% useful active time for the single-item-per-stop toy cycle; skipping empty stations can change that ratio.

### 13.2.3 Model a client-server system beyond average demands

Keep health state when service speed changes by mode and downtime resembles sustained low capacity. Starting in a failed state with exponential repair 0.5/s and no repeat failures, probability of repair within 4 s is 1−e⁻²≈0.865; this transient depends on the initial state, unlike steady availability.

### 13.2.4 Compare traffic assumptions for a circuit-era channel

A channel study can use a baseline constant arrival rate and a richer stochastic-regime model. Compare loss under the same long-run arrival intensity so any difference reflects temporal structure rather than a trivial load change.

#### 13.2.4.1 Pick a clear baseline before introducing regimes

For one available circuit and independent arrivals at 2/s with exponential holding rate 3/s, the stationary busy fraction is 2/(2+3)=0.4; independent Poisson arrivals observe this time fraction. The admitted rate is 1.2/s. For multiple circuits and a finite pool the semantics need revisiting.

#### 13.2.4.2 Preserve a slow or fast arrival regime with an MMPP

Use a modulating chain to choose a Poisson rate conditional on mode; an equal stationary mix of 1 and 9 arrivals/s has mean 5/s, but it need not produce the same occupancy as independent Poisson 5/s. In slow-switching conditions the high-rate mode has time to build a backlog; a fast-switching case can approach the averaged-rate approximation. Compute overflow rewards from joint mode and occupancy when that distinction matters.

### 13.2.5 Measure bounded loss during capacity stress

Use a passive, synthetic capacity case: record excess demand as blocked rather than let model occupancy exceed finite capacity. Mode-specific loss rate is offer intensity times the probability of a full state in that mode. Example: stationary joint probabilities of full and low, full and high equal 0.05 and 0.10, with rates 1/s and 6/s. The modeled lost count rate is 0.65/s, not 0.15/s; divide by overall offered rate for the lost fraction.

## 13.3 Compose two levels instead of enumerating every joint state

Hierarchical modeling keeps local mechanisms detailed while passing a compact model upward. That can cut state growth, but the interface is an approximation unless the aggregation preserves the desired dynamics. In particular a stationary average from a rapidly mixing inner model may not suffice for transient tails.

### 13.3.1 Pass cache effects into a processor performance model

For a cache strategy, estimate local hit rate and service demand, then compute the memory subsystem’s traffic. At 200 instructions/s, miss rates 0.3 or 0.1 imply 60 or 20 modeled memory visits/s if each miss causes one visit. Do not call an improvement if an expensive coherence action adds back the same demand or changes the critical path.

### 13.3.2 Combine capacity and degraded-state probability for performability

Pure reliability asks whether the machine is up; performability weights what it can do in each condition. If a platform has full/half/off states with probabilities (0.80,0.15,0.05) and throughputs (120,60,0) jobs/s, mean capacity is 105 jobs/s and binary availability is 0.95. Neither implies a latency SLA during the half-capacity episodes.

## Practice

**Q.** Why keep two traffic models with the same mean rate? **A.** They make different assumptions about holding times in busy regimes, which matters for finite-buffer loss and delay. **Q.** Can you replace all health modes by mean capacity? **A.** Only for a metric insensitive to the time pattern or under an independently validated approximation. Mean capacity alone cannot predict how long a backlog lasts.
