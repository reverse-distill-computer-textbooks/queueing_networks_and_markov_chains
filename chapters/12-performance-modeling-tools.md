# 12. Choosing a modeling tool and validating its output

These are first-edition tool families, not software installation instructions. Choose a model based on semantics: a queueing solver exploits structured networks, a stochastic-net solver builds reachable states, and a hierarchical tool can combine reliability and performance models. First confirm small instances against equations and keep units, workload, reward and solver assumptions next to every result.

## 12.1 Solve structured queuing models with PEPSY

A network-oriented analysis tool is useful when the topology and service disciplines map to recognized queueing centers. It can choose a solver tied to assumptions such as single class, product form, or a historical approximation. Treat the method selection as part of the model; switching methods after changing a discipline can change both accuracy and runtime.

### 12.1.1 Separate the mathematical model from execution controls

A useful workflow has declarative inputs, solver controls and output reports. Save all three with a short explanation of the metric boundary. This separates a modeling change (e.g. adding a finite buffer) from merely rerunning with a tighter tolerance.

#### 12.1.1.1 Encode centers, classes and paths

For each class record whether it is open or closed, sources or population, per-center visits, service parameters and scheduling discipline. Do not silently normalize a substochastic routing row: in an open network, a row sum of 0.8 can intentionally encode 0.2 exit probability. In a closed model any missing routing mass is a modeling error unless its destination is explicit elsewhere.

#### 12.1.1.2 Read output against conservation checks

Throughput, utilization and queue length should have compatible units and accounting boundaries. For a stable open stream of 10 jobs/s with two average visits to a single server and 15 ms mean service per visit, that server should report 20 visits/s and utilization 0.30. A report with utilization 0.15 strongly suggests the solver received one visit instead of two.

#### 12.1.1.3 Keep numerical controls reproducible

Document solver method, iteration budget, accuracy tolerance, and input variant. When convergence is slow, compare residual as well as successive iterate differences; an iterate can move little while retaining a material error in a sensitive metric. Keep failure and timeout results, rather than silently selecting the last iterate.

### 12.1.2 Map program choices to assumptions

Use exact product-form algorithms only when node disciplines and service assumptions justify factorization. A model with blocking after service may require a full chain or an approximation. Do not select an algorithm merely because a similarly named queue is in the user interface.

### 12.1.3 Audit a small solved network

For a tandem of two M/M/1 stations with arrival rate 4/s and service rates 10/s and 8/s, use 4/s at both stations. Mean response is 1/(10−4)+1/(8−4)=0.4167 s; mean total population is 1.6667. If the output reports 0.25 s, check whether it reports station 2 rather than the full route.

### 12.1.4 Use a visual model editor without losing provenance

A visual editor can catch reversed links and accidental isolated servers, but diagrams are not validated solver inputs. Export or preserve the underlying model, compare routing and class definitions after any visual edit, and rerun a small known-answer fixture. This keeps GUI state from becoming a hidden dependency.

## 12.2 Generate Markov models from stochastic nets with SPNP

When service, failures and repairs depend on discrete resource state, describe reusable places, transitions and token changes instead of listing every generator entry by hand. Exponentially timed transitions and correctly eliminated immediate transitions can yield a tangible CTMC. The convenience does not remove reachability growth.

### 12.2.1 Attach rewards to the states you care about

Choose rewards that map directly to a question, such as 1 for an available server and 0 for a failed server. Time-average availability is then the stationary expected reward. A completed-job count is different: infer its rate from expected firing intensity or the appropriate transition reward.

### 12.2.2 Separate topology from reward queries in the model language

CSPL makes model structure and measures explicit. Conceptually bind rate functions to transitions and use reward functions to observe state or activity. Test the smallest generated marking graph against a hand-enumerated CTMC before importing a larger size or changing several rates.

### 12.2.3 Use interactive construction as an early review

An interactive stochastic-net workflow can reveal bad guards or missing initial tokens by making the graph and marking visible. Confirm that your exported model uses the same initial marking and rate semantics. For example, a place initialized with two tokens often means two available resources, not two queued jobs.

## 12.3 Express reusable performance structures with MOSES

A concise state description is especially valuable for repeated resources and guarded behavior. Preserve the mapping from events to measurable rewards and from modeled components to their units. Backend translation should preserve the state transitions; checking a toy case catches mismatched interpretation.

### 12.3.1 Read MOSEL rules as guarded state transitions

Think in terms of state variables, enabling conditions, changes and rates. In a model that counts busy units, a completion rule should be enabled only above zero and have a rate that reflects how many units can truly complete in parallel. If two units each complete independently at μ, seeing rate μ instead of 2μ identifies a semantic error.

### 12.3.2 Start with a hand-sized fixture before adding scale

Use deliberately small examples to check reachable states and stationary conservation. Holding a logical structure fixed while changing population or server count then becomes a clean experiment instead of a rewrite.

#### 12.3.2.1 Declare a fixed-population central-server loop

Record each token in one location and specify routing when the main processor completes a visit. For two jobs and two centers the occupancy possibilities are (0,2), (1,1), and (2,0). If you count only occupancy and find a fourth tangible state, look for another modeled distinction such as a failed device, not a mysterious new population.

#### 12.3.2.2 Count degraded capacity separately from hard failure

Use one state variable for the number of working processors and define processing rewards by available capacity. With two independent identical processors, per-unit stationary uptime 0.9, and no shared repair constraint, the probabilities of two, one and zero up are 0.81, 0.18 and 0.01. Shared repair crews change that calculation and must be modeled explicitly.

## 12.4 Compose reliability and performance submodels in SHARPE

A hierarchical evaluator helps when one module reports a reliability measure used by a higher-level performance model. State which quantity gets passed upward and why sufficient information survives that interface. Averaging away availability fluctuations is reasonable only in a suitable time-scale regime.

### 12.4.1 Check a closed central-server throughput result

Compare the composed output with a case where each job visits the same two resources once. One circulating job and mean service 3 ms plus 7 ms yields 100 cycles/s and no waiting. More jobs can enable overlapping work, but they cannot raise throughput above the 1/7-ms bottleneck capacity.

### 12.4.2 Track admitted flow in a bounded multiserver queue

With c servers and total capacity K, upward jumps occur at λ only below K; downward jumps occur at min(n,c)μ. For λ=μ=1, c=2, K=2, unnormalized state weights are 1, 1, 1/2, giving blocking 0.2 and admitted rate 0.8 jobs/s. Service center mean occupancy is also 0.8. Do not apply Little’s law to rejected jobs as though they waited.

### 12.4.3 Pair buffer occupancy with server health

With breakdown and repair, augment n by server condition and make service unavailable in failed states. If jobs remain when the server fails, they still contribute to occupancy. Failure may interrupt, restart, reroute or drop service; choose the policy before deriving transitions. Check the zero-failure limit against the ordinary bounded queue.

## 12.5 Select by semantics, auditability and scale

Make a short capabilities matrix: workload type, load dependence, interruption behavior, solver type, state-space size, and traceable inputs. A small chain is preferable when it exposes a mechanism the queueing approximation hides. Conversely, avoid explicit reachability where exact network structure answers the same question.

## Self-check

**Q.** Two methods agree on occupancy but disagree on throughput. Which test comes first? **A.** Verify metric boundaries and per-class visit counts; a center rate and a cycle rate legitimately differ. **Q.** A reward equals one while a server is up. Does its mean equal request success probability? **A.** Only under an appropriate arrival sampling model and if availability is the whole success condition.
