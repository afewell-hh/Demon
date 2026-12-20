# Ritual Examples

Sample ritual YAML definitions demonstrating Demon features.

## Contents

- **echo.yaml** — Basic ritual using the echo capsule
- **echo-sequence.yaml** — Three echo tasks run in order (see *Task sequences* below)
- Other example rituals demonstrating approval gates, timers, and workflows

## Running Examples

```bash
# Run the echo ritual
cargo run -p demonctl -- run examples/rituals/echo.yaml
```

## Task sequences

`demonctl run` executes a multi-task ritual in definition order under one run ID.
`--save` stores only the final task's result.

Supported subset (validated before the first dispatch):

- every state is a `task` with `refName: echo`;
- state names are unique;
- every task except the last sets `end: false`, and the last sets `end: true`.

Anything else is rejected with an error naming the step and reference. Policy
(`WARDS_*` quotas) is checked before each dispatch; a denied or failed step stops
the run with a non-zero exit, names the step, and runs no later step.

Compatibility: files with more than one state previously ran only the first
task and exited 0. Those that contain `container-exec`, `graph` or any other
non-echo step (or ambiguous `end` flags) now fail instead of silently skipping,
and nothing is executed. Single-task files behave as before, including non-echo
capsules and `end: false`. Passing values between tasks is not supported.

```bash
cargo run -p demonctl -- run examples/rituals/echo-sequence.yaml --save
```

## See Also

- [Demonctl](../../demonctl/) — CLI tool for running rituals
- [Echo Capsule](../../capsules/echo/) — Sample capsule implementation
- [Engine](../../engine/) — Ritual orchestration engine
