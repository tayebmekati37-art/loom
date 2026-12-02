# M7 Dataflow: Liveness Analysis

## What it is

Backward liveness analysis over the ControlFlowGraph:

    live_in[B]  = uses[B] + (live_out[B] - defs[B])
    live_out[B] = union of live_in[S] for S in successors(B)

A variable is live at a point if some path from that point reaches
a use before a redefinition. Fixed-point iteration terminates when no
block live_in/live_out changes.

## Statement shapes handled (as of M7.3a)

- Move { Variable(x), target }       : x used (if not already defined), target defined
- Move { Literal/LiteralString, t }  : t defined only
- Add { target, .. }                 : target defined
- Subtract/Multiply/Divide { v, t }  : v used if non-numeric, t defined
- Compute { target, expr }           : expr variable refs used, target defined
- Display { variable: Some(x) }      : x used
- If { condition }                   : left/right used if non-numeric

## Intentionally deferred

Loop-condition uses are not tracked for:

- For { until, .. }
- PerformUntil { condition, .. }
- PerformVarying { until, .. }

These constructs contribute no uses (they hit the catch-all arm).
Variables only read inside a loop condition may be underreported as
live. Known limitation, not a bug.

Nested If and For bodies are not visited by compute_use_def because
cfg.rs::split_into_blocks separates them into their own CFG blocks.
Their uses are tracked via the block their statements land in.

## How it is tested

tests/dataflow_tests.rs (6 tests) hand-builds ControlFlowGraphs so
block boundaries are exact -- independent of split_into_blocks grouping:

- single_block_define_only_has_no_liveness
- sequential_blocks_carry_liveness_across_boundary
- loop_carried_variable_is_live_across_iterations
- display_variable_creates_use
- compute_expression_creates_uses
- if_condition_creates_uses

The last three specifically prove the M7.3a compute_use_def extensions
(Display.variable, Compute.expr, If.condition). Each would fail against
the pre-M7.3a implementation.

## Not wired into CLI (yet)

analyze() is exposed as a library function; no CLI subcommand calls it.
A future milestone may add an analyze subcommand or fold liveness
results into validate. The M7 acceptance criterion (implemented
analyses have explicit invariants and regression coverage) is
satisfied by this doc plus tests/dataflow_tests.rs.

## How to extend

Adding a new use site:
  1. Add a match arm to compute_use_def
  2. Add a test to tests/dataflow_tests.rs that fails before the change

Adding a new analysis (reaching defs, dead store, etc.):
  1. Add a new fn pub fn analyze_<name>(cfg) alongside analyze
  2. Do not modify analyze itself; liveness semantics are fixed

Keep analyses separate so downstream consumers can pick which they need.