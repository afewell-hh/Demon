# Demon MVP — Contract

## Active Objective — First App, Verified by a Real Run

Status: **Active** (Epic [#346](https://github.com/afewell-hh/Demon/issues/346), story [#348](https://github.com/afewell-hh/Demon/issues/348)). This section is the single current objective and progress measure. The M0/M1 checkboxes further down are **historical** delivery records; they do not show that this demonstration works.

### Goal

An application author asks an agent to build small, replaceable components, then understands and debugs the result by inspecting an actual run. The same versioned application definition is used to author, execute and inspect, and each saved run identifies the exact definition and the values passed between steps.

An agent helps **develop** the application. An ordinary run **must not** require a coding agent (ADR-0001: "agent-ready, not agent-required").

### First app: server port capacity calculator

Three operations, with all network arithmetic kept in the example application: compute demand, compute available server ports, compare their *actual* outputs.

Assumptions: eight equal-speed links per server; eight switches with 64 ports each, 32 of them uplinks (32 server-facing ports per switch); one port per link; no breakouts; no other reservations; aggregate port counts only.

| Trial | Required | Available | Expected result |
|---|---:|---:|---|
| 1. 32 servers | 256 | 256 | Exact fit |
| 2. 33 servers | 264 | 256 | Short 8 (demand-driven) |
| 3. 32 servers, one reserved server port per switch | 256 | 248 | Short 8 (capacity-driven) |

Why two different causes give the same shortfall: in trial 2, **demand** rises from 256 to 264 (one more server × 8 links) while capacity stays 8 × 32 = 256. In trial 3, demand stays 256 while **capacity** falls from 256 to 248 (8 switches × 31 usable server ports). Both are short by eight, so the final number alone cannot say which cause applies; only the recorded demand and capacity outputs of each run can. The reservation rule is added after trials 1 and 2 run. A reviewer opens the two shortfalls side by side, must tell which is demand-caused and which is capacity-caused, and must be able to identify a failed step and its unexecuted dependents.

### Reconciling ADR-0001 with this contract

[ADR-0001](../adr/ADR-0001-meta-paas-scope.md) (status Proposed, undated) frames Demon as a general Meta-PaaS with a workflow engine; the Non-goals below list "full workflow orchestration". For this milestone:

- **Minimum composition needed:** sequential steps where a later step consumes the recorded output of an earlier step, and a step is reported as failed or not executed when a dependency fails. Nothing more.
- **Out of this milestone:** general orchestration, branching/looping, scheduling, multi-tenant composition, and new platform infrastructure the demo does not expose a need for.
- **Runtime direction** is undecided; it is recorded on epic #346 after the evidence from #349 and #350.

ADR-0001 is not edited.

### Acceptance criteria

A behavior is accepted when someone other than the implementer records: exact revision, unchanged runnable commands, exit codes, observed output, and a list of untested claims. Use synthetic inputs and a local environment; no credentials or raw environment dumps.

Remaining stories, in order: #351 (execute every task in order and fail visibly), #352 (actual outputs into the comparison), #353 (inspect a run by ID), #354 (reservation rule and fresh-reviewer explanation).

### Progress and evidence

Progress is the last independently reproduced user behavior, with linked evidence. The M0 percentage is no longer the current measure.

| Field | Value |
|---|---|
| Revision tested | `788739b666fe3eccea9daac281c9c8c0addb0d29` (`main`) |
| Reproduced working | **Single echo task** via `demonctl run examples/rituals/echo.yaml`-style ritual: exit 0, message echoed once, saved result matches ([#347](https://github.com/afewell-hh/Demon/issues/347#issuecomment-7896417044), case 1) |
| Reproduced failure | **Second task skipped, run reports success** (echo A then echo B: exit 0, B never printed, saved result is A) ([#347](https://github.com/afewell-hh/Demon/issues/347#issuecomment-7896417044), case 2) |
| Reproduced failure | **Broken second task reported as success** (echo A then unknown `refName`: exit 0, no diagnostic, success result saved) (#347 case 3) |
| Next behavior to reproduce | Every task executes in order, or the run fails naming the step (#351), checked with the unchanged #347 check |

Update this table only when an independent verifier links their evidence.

### Observed results vs. source inspection

**Observed (ran on `788739b`)**, from [#347](https://github.com/afewell-hh/Demon/issues/347#issuecomment-7896417044) and [#349](https://github.com/afewell-hh/Demon/issues/349#issuecomment-7896422115):

- Single echo: reproduced (exit 0).
- Two tasks, echo then echo: only the first runs; exit 0. Reproduced failure.
- Two tasks, echo then unknown `refName`: exit 0, success saved, no diagnostic. Reproduced failure.
- Two tasks whose second is `container-exec` touching a file: exit 0, no side effect. The second task is silently dropped.
- A CLI run persisted nothing under `$HOME`. Running outside the repo root fails with `Schema not found for capsule: echo` (cause not investigated).
- `cargo test -p runtime --test ritual_api_spec`: 9 passed. The runner in that test is a stub, so real dispatch is not covered. `cargo test -p engine --lib rituals::state`: 3 passed.

**Source inspection only (not run)**, pinned to `788739b`:

- The engine uses only the first state of a ritual (`engine/src/rituals/mod.rs`, `states.first()`), which is consistent with the observed failures above.
- `demonctl run --replay` is parsed and ignored (`demonctl/src/main.rs`, `replay: _`).
- Flow submission (`POST /api/flows/submit`, `demonctl flow import`) checks that top-level manifest keys exist and returns a digest; TODOs for events, audit and contract checks are unimplemented (`operate-ui/src/agent_flows.rs`). Related tests were not run.
- `/canvas` renders hard-coded `mockData` (`operate-ui/templates/canvas_viewer.html`); not run in a browser.
- App Pack alias path rejects packs with more than one step; not run (needs a container runtime).
- The HTTP ritual-run path (`runtime/src/server/rituals/`) is a second executor that stores run records (`runs.json`) but has no step list.
- `EventLog::append` is called only from tests in this tree; no production writer connects the engine or the HTTP runner to the log. NATS-backed `event_log_replay_spec` tests are `#[ignore]`.

**Not evidence:** #343 and #344 resolve to open issues, not merged work, so claims they would prove remain unproven.

### Capability status (as of `788739b`)

**Observed** = reproduced by running; **Source-read** = from reading code only; **Illustrative** = mock data; **Future** = goal only.

| Area | Status | Basis |
|---|---|---|
| Single-task `demonctl run` with echo capsule | Working | Observed (#347 case 1) |
| Multiple tasks in one ritual | **Broken** — later tasks skipped, run reports success | Observed (#347 cases 2 and 3, #349) |
| `demonctl run --replay` | Not implemented — flag ignored | Source-read |
| State reconstruction from recorded events (`RitualState::replay`) | Exists as a library; folds events without re-dispatching | Unit tests observed; no production writer feeds it (source-read) |
| Safe resumption of a run after a crash | **Future** — no per-step completion record or idempotency key per step | Source-read (#349) |
| Flow submission | Validate + digest only; no persistence, events or execution | Source-read |
| Canvas UI (`/canvas`) | **Illustrative** — mock data | Source-read |
| Runs list/detail, approvals, wards, TTL | Historical M0/M1 records; not re-verified for this goal | Checkboxes below |
| Run record naming the exact app definition and per-step values | **Future** | #349, #353 |
| Reservation-rule shortfall comparison | **Future** | #354 |
| General orchestration, runtime decision | **Future / undecided** | #346 |

### Historical record

Prior milestone results (M0, M1, epics MVP-E1…E10, [`docs/status/`](../status/)) remain valid records of what was delivered at the time.

---

# Historical Scope (M0/M1)

## Problem & Personas
- Problem: Platform teams need secure, auditable workflow automation with human approval gates and policy enforcement
- Primary personas: Platform engineers, DevOps teams, security engineers requiring controlled automation

## Must-have Capabilities (M0)
- [x] M0-1: Basic Ritual Execution — Acceptance: Can run `cargo run -p demonctl -- run examples/rituals/echo.yaml`, echo capsule prints "Hello from Demon!", JSON event for `ritual.completed:v1` is emitted
- [x] M0-2: Event Persistence to JetStream — Acceptance: Events published to `demon.ritual.v1.<ritualId>.<runId>.events` subject, includes `ritual.started:v1`/`ritual.state.transitioned:v1`/`ritual.completed:v1`, `nats stream info RITUAL_EVENTS` shows non-zero message count, deterministic replay capability
- [x] M0-3: Policy Decisions (Wards) — Acceptance: Support `WARDS_CAP_QUOTAS` configuration, emit `policy.decision:v1` events with camelCase quota block `{limit, windowSeconds, remaining}`, allow → deny transitions when quotas exceeded, reason field shows `null` for allow, `"limit_exceeded"` for deny (PR #75)
- [x] M0-4: Approval Gates — Acceptance: Emit `approval.requested:v1` events, REST API for granting approvals, first-writer-wins semantics (200 OK vs 409 conflict), emit `approval.granted:v1` or `approval.denied:v1` events, idempotent approval resolution
- [x] M0-5: TTL Auto-Deny — Acceptance: TTL worker consumes timer events from JetStream, automatic emission of `approval.denied:v1` with `reason:"expired"`, configurable `APPROVAL_TTL_SECONDS`, timer cancellation on terminal decisions
- [x] M0-6: Operate UI - Runs List — Acceptance: `/runs` endpoint lists all runs, `/runs/<id>` shows detailed run timeline, pages render without template errors, UI displays events in chronological order
- [x] M0-7: REST API for Runs — Acceptance: `/api/runs` returns array of runs (≥1), `/api/runs/<id>` returns detailed run with events, API supports filtering and querying events, JSON responses properly formatted
- [x] M0-8: Development Environment — Acceptance: `make dev` command starts NATS and builds workspace, Docker Compose configuration for NATS JetStream, configurable ports (`NATS_PORT=4222`, `NATS_MON_PORT=8222`), seed script for demo data

## Should-have (M1)
- [x] M1-1: Enhanced UI Dashboard — Acceptance: Real-time event streaming, filtering and search capabilities, approval action buttons in UI (PR #105)
- [x] M1-2: Multi-tenant Support — Acceptance: Namespace isolation, per-tenant quotas and policies (PR #107)
- [x] M1-3: Advanced Policy Engine — Acceptance: Time-based policies, complex approval workflows, escalation chains (PR #108, #109)

## Non-goals
- Full workflow orchestration (use existing tools like GitHub Actions/GitLab CI)
- General-purpose messaging platform (NATS JetStream handles this)
- User management and authentication (integrate with existing systems)

## Release Criteria
- [x] All M0 checked
- [x] CI green on main (all required checks)
- [x] "replies-guard" required + passing
- [x] Docs: README quickstart + HOWTOs updated
- [x] Smoke demo script passes (Playwright)

### M1 Completion Reference
- M1-1 (UI Dashboard): PR #105 → SHA 3c6fa76
- M1-2 (Multi-tenant): PR #107 → SHA 02c5a37
- M1-3 (Policy Engine): PR #108 → SHA c77e208, PR #109 → SHA 810d7e7

## Risks & Open Questions
- NATS JetStream operational complexity in production environments
- Approval UI UX for complex approval scenarios
- Policy engine extensibility vs simplicity trade-offs
