# 2. Modeling systems with Markov chains and rewards

A state is useful only if it contains enough information to predict the next random event. The skill in Markov modeling is to preserve what affects the answer without encoding irrelevant history.

## 2.1 Markov processes as state models

Model the evolution X(t) and specify what is observable at each modeled instant. A state may include queue length, component availability and remaining service phase. State names alone do not justify memoryless evolution.

### 2.1.1 The present-state sufficiency condition

Conditioned on the complete present state, the conditional distribution of the future is independent of the earlier path. With deterministic service lengths, a busy/idle bit is usually insufficient to predict completion time. Track the elapsed or residual work, or explicitly replace the service law with a phase approximation and validate the approximation.

### 2.1.2 Chains with discrete state sets

A countable state space can evolve on discrete steps or in continuous time. Decide whether one step is a physical tick, a transition event, or a synthetic numerical operation. Sampling a chain only when its state changes gives a different stationary weighting from sampling time uniformly.

#### 2.1.2.1 Jumping on discrete steps

With row vectors, initial α evolves to αPᵏ after k steps of a homogeneous chain. P must be nonnegative with rows summing to one. If choosing a sampling period, recognize that a state can transition two or more times between observations.

#### 2.1.2.2 Competing clocks in continuous time

For a generator Q, qᵢⱼ≥0 off-diagonal and qᵢᵢ=−Σⱼ≠ᵢqᵢⱼ. Leave i after an exponential holding time of rate −qᵢᵢ and choose j with probability qᵢⱼ/(−qᵢᵢ). If the exit rate is zero, the state is absorbing. The infinitesimal description does not permit treating Q directly as a probability matrix.

#### 2.1.2.3 Keeping the two clocks straight

DTMC stationary probabilities solve π=πP; CTMC time occupancies solve πQ=0, with π1=1. Two states with an A-to-B rate of 1/s and a B-to-A rate of 3/s alternate at jump epochs, but spend three quarters of clock time in the first state. Uniformization adds fictitious self transitions and preserves clock-time stationarity.

## 2.2 Building a model someone can trust

Write down a boundary, a question, a unit convention, states, transitions, initial conditions, and measured quantities. Do not jump straight from a system diagram to steady-state utilization: some questions depend on the startup state or on rare events during a mission window.

### 2.2.1 From question to checked decision

Specify metrics and decision tolerance; build a small structural model; estimate rates from traces; run a solver; validate state totals, limiting cases and observed metrics; then revise. If one uncertain rate dominates ranking, improve its measurement before adding detail elsewhere.

### 2.2.2 Defining the measurement before solving

Availability is a fraction of time, failures per hour is an event rate, and reliability is the probability of no failure by an elapsed time. A system repaired quickly may have high availability and low mission reliability. Encode these as separate queries.

#### 2.2.2.1 Worked two-state availability

An active device fails at 0.02/h and repairs at 0.5/h. Flow balance gives down fraction 0.02/0.52≈0.0385; failure frequency is 0.02 times up fraction≈0.0192/h. Reliability over a fresh ten-hour run is exp(−0.2)≈0.8187, regardless of the repair rate.

#### 2.2.2.2 Accumulating time and transition rewards

A reward rate rᵢ attached to state i yields stationary average πr and expected cumulative reward ∫₀ᵀp(t)r dt. For an impulse cᵢⱼ per transition, the local expected reward rate is Σⱼ≠ᵢqᵢⱼcᵢⱼ. This supports queries such as energy, work done, and maintenance cost without confusing units.

#### 2.2.2.3 Example: service delivered while degraded

A mirrored service has states 2, 1 and 0 working replicas. Take independent replicas with fail and repair rates 0.1/h and 0.9/h, each with its own repair capacity; availability of one replica is 0.9. The state probabilities are then 0.81,0.18,0.01. If throughput reward is 100,40,0 units/h respectively, average throughput is 88.2 units/h. A shared repair technician changes the repair transitions and destroys the independent binomial shortcut.

### 2.2.3 Generating states rather than listing them

Define transitions at the component level and generate only reachable states from valid initial markings. Compare a hand-enumerated small case to the generated model. Reachability checks conservation but not that the enabled rates represent reality.

#### 2.2.3.1 Places, tokens, transitions

A Petri net uses tokens to represent jobs or resources, with input arcs consuming tokens and output arcs creating them. A two-stage pipeline transition may require a job and a free output slot; adding the slot token prevents modeling impossible buffer occupancy.

#### 2.2.3.2 Exponentially timed and immediate firings

A generalized stochastic Petri net distinguishes timed transitions from immediate ones. A marking enabling an immediate transition is vanishing in the CTMC time accounting; resolve its immediate successors with appropriate priorities and branching weights. A loop of vanishing markings with no escape invalidates naive elimination.

#### 2.2.3.3 Annotating states and firings with rewards

Use a stochastic reward net when rates, guards or measured rewards depend on the marking. An example is a repair transition enabled only while a technician is free, with a charge upon entry to repair and a capacity reward by number of working servers. Keep these meanings separate from state probabilities.

#### 2.2.3.4 From a net to an answer

Generate reachable markings; resolve vanishing markings; build the generator of tangible states; solve transient or stationary probabilities; accumulate the relevant rewards. Independently verify every row sum zero, that reachable states obey capacities, and that shared resources cannot be consumed twice.

#### 2.2.3.5 Scaling a token model without losing semantics

Suppose a cell has two identical workers and one shared maintenance slot. A count model can replace individually named workers only if rates and rewards are symmetric. Check that two active workers fail at total rate 2λ but one occupied repair slot completes at μ, not 2μ. Add a low-state-count fixture before changing worker counts.

## Self-check

**Q.** Is the stationary distribution an appropriate answer to ‘how many requests will be lost in the first second after boot?’

**A.** Not generally. Compute transient probabilities from the boot state and accumulate the event reward over the first second; use steady state only when initial effects are provably small for the question.
