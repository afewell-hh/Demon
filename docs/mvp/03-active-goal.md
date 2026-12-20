# Active Goal — First App, Verified by a Real Run

Status: **Active** (Epic [#346](https://github.com/afewell-hh/Demon/issues/346), story [#348](https://github.com/afewell-hh/Demon/issues/348))
Scope source: the [MVP contract](./01-mvp-contract.md) remains the single scope document; this page is its active objective and progress measure.

## Goal

An application author asks an agent to build small, replaceable components, then understands and debugs the result by inspecting an actual run. The same versioned application definition is used to author, execute and inspect. Each saved run identifies the exact definition and the values passed between steps.

An agent helps **develop** the application. An ordinary run **must not** require a coding agent (this keeps the ADR-0001 principle "agent-ready, not agent-required").

## First app: server port capacity calculator

Three operations, with all network arithmetic kept in the example application: compute demand, compute available server ports, compare their *actual* outputs.

Assumptions: eight equal-speed links per server; eight switches with 64 ports each, 32 of them uplinks; one port per link; no breakouts; no other reservations; aggregate port counts only.

| Trial | Required | Available | Expected result |
|---|---:|---:|---|
| 1. 32 servers | 256 | 256 | Exact fit |
| 2. 33 servers | 264 | 256 | Short 8 (demand-driven) |
| 3. 32 servers, one reserved server port per switch | 256 | 248 | Short 8 (capacity-driven) |

The reservation rule is added after trials 1 and 2 run. A reviewer opens the two shortfalls side by side and must tell which is demand-caused and which is capacity-caused, and must be able to identify a failed step and its unexecuted dependents.

## Reconciling ADR-0001 with the MVP contract

[ADR-0001](../adr/ADR-0001-meta-paas-scope.md) (status Proposed, undated) frames Demon as a general Meta-PaaS with a workflow engine. The MVP contract lists "full workflow orchestration" as a non-goal. For this milestone:

- **Minimum composition needed:** sequential steps where a later step consumes the recorded output of an earlier step, and a step is reported as failed or not executed when a dependency fails. Nothing more.
- **Out of this milestone:** general orchestration, branching/looping, scheduling, multi-tenant composition, and any new platform infrastructure the demo does not expose a need for.
- **Runtime direction** is undecided. The decision is recorded on the epic [#346](https://github.com/afewell-hh/Demon/issues/346) after the evidence from #349 and #350.

ADR-0001 is not edited; it stays as the original decision.

## Next unfinished user behavior

**Not yet demonstrated:** a second task's result and failure are visible from the public `demonctl run` command. Independent check: [#347](https://github.com/afewell-hh/Demon/issues/347). Then: #351 (first implementation), #352 (actual outputs into the comparison), #353 (inspect by run ID), #354 (reservation rule and fresh-reviewer explanation).

Evidence needed to accept a behavior: exact revision, unchanged runnable commands, exit codes, observed output, and a list of untested claims, recorded by someone other than the implementer. Use synthetic inputs and a local environment; no credentials or raw environment dumps.

## Progress measure

Checked boxes in the [MVP contract](./01-mvp-contract.md) record past milestone delivery. They **do not** establish that this demonstration works.

| Field | Value |
|---|---|
| Last independently reproduced user behavior | **None recorded for this goal.** |
| Evidence | — (to be linked here from #347 and later stories: revision, commands, results) |
| Next behavior to reproduce | Second task executed or visibly failed via `demonctl run` (#347) |

Update this table only when an independent verifier links their evidence.

## Capability status (as of main `788739b`)

Labels: **Working** = exercised by code paths and tests read during this review; **Partial** = exists but incomplete; **Illustrative** = sample or mock data; **Future** = goal only. "Not independently reproduced" applies to every row until #347 lands; this page was written from reading source, not from running the demo.

| Area | Status | Basis |
|---|---|---|
| Single-ritual `demonctl run` with echo capsule, event emission | Working (historical M0-1; not re-run for this goal) | MVP contract; execution of multi-task rituals is **unverified**, see #347 |
| Multiple tasks in one ritual | **Unverified** — suspected to skip later tasks without error | #347 |
| `demonctl run --replay` | **Partial/not implemented** — the flag is parsed but ignored (`demonctl/src/main.rs`, `replay: _`) | source read |
| Flow submission (`POST /api/flows/submit`, `demonctl flow import`) | **Partial** — validates the manifest, returns its digest; does not persist, emit events or execute (TODOs in `operate-ui/src/agent_flows.rs`) | source read |
| Canvas UI (`/canvas`) | **Illustrative** — renders hard-coded `mockData` and simulated telemetry (`operate-ui/templates/canvas_viewer.html`); not a view of a real run | source read |
| Runs list/detail, approvals, wards, TTL | Working per historical M0/M1 records; not re-verified here | MVP contract |
| Run record naming the exact app definition and per-step values | **Future** | #349, #353 |
| Reservation-rule shortfall comparison | **Future** | #354 |
| General orchestration, runtime decision | **Future / undecided** | #346 |

## History

Prior milestone results (M0, M1, epics MVP-E1…E10, status reports in [`docs/status/`](../status/)) are unchanged and remain valid records of what was delivered at the time.
