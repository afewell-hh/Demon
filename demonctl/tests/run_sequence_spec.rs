//! Real-binary regression tests for ordered multi-task echo sequences (#351).
use assert_cmd::prelude::*;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

const STALE: &str = "{\"stale\":\"sentinel\"}";

fn workspace_root() -> std::path::PathBuf {
    std::env::current_dir()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn task(name: &str, ref_name: &str, args: &str, end: bool) -> String {
    format!(
        "  - name: {name}\n    type: task\n    action:\n      functionRef:\n        refName: {ref_name}\n        arguments:\n{args}\n    end: {end}\n"
    )
}

fn echo(name: &str, msg: &str, end: bool) -> String {
    task(name, "echo", &format!("          message: \"{msg}\""), end)
}

fn ritual(tasks: &[String]) -> String {
    format!(
        "id: seq-ritual\nversion: '1.0'\nstates:\n{}",
        tasks.concat()
    )
}

struct Run {
    out: Output,
    dir: TempDir,
}

impl Run {
    fn stdout(&self) -> String {
        String::from_utf8_lossy(&self.out.stdout).into_owned()
    }
    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.out.stderr).into_owned()
    }
    /// Standalone-line occurrences of `s` (echo prints the message on its own line).
    fn lines_of(&self, s: &str) -> usize {
        self.stdout().lines().filter(|l| *l == s).count()
    }
    /// Order of the given messages as printed on stdout.
    fn order(&self, msgs: &[&str]) -> Vec<String> {
        self.stdout()
            .lines()
            .filter(|l| msgs.contains(l))
            .map(String::from)
            .collect()
    }
    fn code(&self) -> i32 {
        self.out.status.code().unwrap_or(-1)
    }
}

/// Run `demonctl run <yaml> --save` with a pre-seeded stale `result.json`.
fn run_yaml(yaml: &str, env: &[(&str, &str)]) -> Run {
    let dir = TempDir::new().unwrap();
    let spec = dir.path().join("ritual.yaml");
    fs::write(&spec, yaml).unwrap();
    let outdir = dir.path().join("out");
    fs::create_dir_all(&outdir).unwrap();
    fs::write(outdir.join("result.json"), STALE).unwrap();
    let mut cmd = Command::cargo_bin("demonctl").unwrap();
    cmd.current_dir(workspace_root())
        .env_remove("WARDS_GLOBAL_QUOTA")
        .env_remove("WARDS_QUOTAS")
        .env_remove("WARDS_CAP_QUOTAS")
        .args([
            "run",
            spec.to_str().unwrap(),
            "--save",
            "--output-dir",
            outdir.to_str().unwrap(),
        ]);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    Run { out, dir }
}

fn assert_stale_untouched(r: &Run) {
    let p: &Path = &r.dir.path().join("out/result.json");
    assert_eq!(
        fs::read_to_string(p).unwrap(),
        STALE,
        "stale result.json must not be replaced"
    );
}

fn echoed(r: &Run) -> String {
    let out = fs::read_to_string(r.dir.path().join("out/result.json")).unwrap();
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_ne!(out, STALE, "result.json is still the stale sentinel");
    assert_eq!(v["result"]["success"], true);
    v["result"]["data"]["echoed_message"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn given_two_echoes_when_run_then_both_execute_once_in_order_and_last_is_saved() {
    for (a, b) in [("alpha-1", "beta-2"), ("beta-2", "alpha-1"), ("x y", "zed")] {
        let r = run_yaml(
            &ritual(&[echo("First", a, false), echo("Second", b, true)]),
            &[],
        );
        assert_eq!(r.code(), 0, "{}", r.stderr());
        assert_eq!(r.lines_of(a), 1);
        assert_eq!(r.lines_of(b), 1);
        assert_eq!(r.order(&[a, b]), vec![a.to_string(), b.to_string()]);
        assert_eq!(echoed(&r), b, "only the final result is saved");
    }
}

#[test]
fn given_three_echoes_when_run_then_definition_order_and_final_result_saved() {
    let msgs = ["m-one", "m-two", "m-three"];
    let r = run_yaml(
        &ritual(&[
            echo("S1", msgs[0], false),
            echo("S2", msgs[1], false),
            echo("S3", msgs[2], true),
        ]),
        &[],
    );
    assert_eq!(r.code(), 0, "{}", r.stderr());
    assert_eq!(r.order(&msgs), msgs.map(String::from).to_vec());
    for m in msgs {
        assert_eq!(r.lines_of(m), 1);
    }
    assert_eq!(echoed(&r), "m-three");
}

#[test]
fn given_a_sequence_with_policy_events_when_run_then_one_run_id_is_used_for_every_step() {
    let r = run_yaml(
        &ritual(&[
            echo("A", "rid-a", false),
            echo("B", "rid-b", false),
            echo("C", "rid-c", true),
        ]),
        &[("WARDS_GLOBAL_QUOTA", "{\"limit\":100,\"windowSeconds\":60}")],
    );
    assert_eq!(r.code(), 0, "{}", r.stderr());
    let ids: Vec<String> = r
        .stdout()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("\"runId\": \""))
        .map(|l| l.trim_end_matches(&['"', ','][..]).to_string())
        .collect();
    // 3 policy.decision events + 1 completion event, all carrying the same run id.
    assert!(ids.len() >= 4, "expected >=4 runId fields, got {ids:?}");
    assert!(ids.iter().all(|i| i == &ids[0]), "run ids differ: {ids:?}");
}

#[test]
fn given_an_unknown_ref_in_the_middle_when_run_then_rejected_before_any_dispatch() {
    let r = run_yaml(
        &ritual(&[
            echo("A", "pre-unknown", false),
            task("Mid", "no_such_ref_xyz", "          message: \"m\"", false),
            echo("C", "post-unknown", true),
        ]),
        &[],
    );
    assert_ne!(r.code(), 0);
    let err = r.stderr();
    assert!(
        err.contains("no_such_ref_xyz") && err.contains("Mid"),
        "{err}"
    );
    assert_eq!(
        r.lines_of("pre-unknown"),
        0,
        "validation must precede dispatch"
    );
    assert_eq!(r.lines_of("post-unknown"), 0);
    assert!(!r.stdout().contains("ritual.completed"));
    assert_stale_untouched(&r);
}

#[test]
fn given_inert_container_exec_or_graph_after_echo_when_run_then_rejected_and_not_executed() {
    let marker = TempDir::new().unwrap();
    let marker_file = marker.path().join("SIDE_EFFECT");
    let container = task(
        "Exec",
        "container-exec",
        &format!(
            "          imageDigest: \"busybox@sha256:{}\"\n          command: [\"touch\", \"{}\"]",
            "0".repeat(64),
            marker_file.display()
        ),
        true,
    );
    let graph = task(
        "Graph",
        "graph",
        "          operation: create\n          scope: {tenantId: t, projectId: p, namespace: n, graphId: g}\n          seed: []",
        true,
    );
    for (step, name) in [(container, "container-exec"), (graph, "graph")] {
        let r = run_yaml(&ritual(&[echo("A", "pre-inert", false), step]), &[]);
        assert_ne!(r.code(), 0);
        assert!(r.stderr().contains(name), "{}", r.stderr());
        assert_eq!(r.lines_of("pre-inert"), 0);
        assert!(!marker_file.exists());
        assert_stale_untouched(&r);
    }
}

#[test]
fn given_ambiguous_end_flags_when_run_then_rejected_before_dispatch() {
    let cases = [
        // every step end:false
        vec![echo("A", "amb-a", false), echo("B", "amb-b", false)],
        // end:true before the final step
        vec![echo("A", "amb-a", true), echo("B", "amb-b", true)],
        // duplicate state names
        vec![echo("A", "amb-a", false), echo("A", "amb-b", true)],
    ];
    for tasks in cases {
        let r = run_yaml(&ritual(&tasks), &[]);
        assert_ne!(r.code(), 0);
        assert!(r.stderr().contains("ambiguous sequence"), "{}", r.stderr());
        assert_eq!(r.lines_of("amb-a"), 0);
        assert_eq!(r.lines_of("amb-b"), 0);
        assert_stale_untouched(&r);
    }
}

#[test]
fn given_a_denied_middle_step_when_run_then_fails_naming_step_with_no_later_effect() {
    // Quota of one echo dispatch: step 1 is allowed, step 2 is denied.
    let r = run_yaml(
        &ritual(&[
            echo("Allowed", "pol-first", false),
            echo("Denied", "pol-second", false),
            echo("Never", "pol-third", true),
        ]),
        &[("WARDS_GLOBAL_QUOTA", "{\"limit\":1,\"windowSeconds\":60}")],
    );
    assert_ne!(r.code(), 0);
    let err = r.stderr();
    assert!(
        err.contains("step 2") && err.contains("Denied") && err.contains("echo"),
        "{err}"
    );
    assert_eq!(r.lines_of("pol-first"), 1, "earlier step ran exactly once");
    assert_eq!(r.lines_of("pol-second"), 0);
    assert_eq!(r.lines_of("pol-third"), 0);
    assert!(!r.stdout().contains("ritual.completed"));
    assert_stale_untouched(&r);
}

#[test]
fn given_a_single_echo_task_when_run_then_behaviour_is_unchanged() {
    // end:true and end:false (legacy: treated as terminal) both still succeed.
    for end in [true, false] {
        let r = run_yaml(&ritual(&[echo("Only", "single-msg", end)]), &[]);
        assert_eq!(r.code(), 0, "{}", r.stderr());
        assert_eq!(r.lines_of("single-msg"), 1);
        assert_eq!(echoed(&r), "single-msg");
    }
}

#[test]
fn given_a_single_unknown_ref_when_run_then_fails_and_saves_nothing() {
    let r = run_yaml(
        &ritual(&[task(
            "Only",
            "no_such_single",
            "          message: \"m\"",
            true,
        )]),
        &[],
    );
    assert_ne!(r.code(), 0);
    assert!(r.stderr().contains("no_such_single"));
    assert_stale_untouched(&r);
}
