use serde_json::Value;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_esdieff"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/scim-device"))
        .args(["--color", "never", "scim"])
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn the_draft_device_links_resolve_to_the_supplied_thing_and_object() {
    let output = run(&[
        "--edition",
        "draft-13",
        "--device",
        "device.json",
        "--format",
        "json",
        "thermometer.sdf.json",
        "heartrate.sdf.json",
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["request"]["scim"]["edition"], "draft-13");
    assert_eq!(report["outcome"]["disposition"], "passed");
    assert_eq!(report["result"]["links"]["matched"], 2);
    let entries = report["result"]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["target"]["root"], 1);
    assert_eq!(entries[0]["target"]["pointer"], "/sdfThing/thermometer");
    assert_eq!(entries[1]["target"]["root"], 2);
    assert_eq!(entries[1]["target"]["pointer"], "/sdfObject/healthsensor");
}

#[test]
fn one_unreadable_candidate_prevents_confirming_unique_matches() {
    let output = run(&[
        "--edition",
        "draft-13",
        "--device",
        "device.json",
        "--format",
        "json",
        "thermometer.sdf.json",
        "heartrate.sdf.json",
        "missing.sdf.json",
    ]);
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(output.stderr.is_empty());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["result"]["links"]["undetermined"], 2);
    assert_eq!(report["result"]["entries"][0]["status"], "unavailable");
    assert_eq!(report["result"]["entries"][0]["unavailable_source"], 3);
    assert_eq!(report["result"]["entries"][0]["target"]["root"], 1);
}

#[test]
fn ambiguity_reports_two_model_sources_and_their_shared_effective_pointer() {
    let output = run(&[
        "--edition",
        "draft-13",
        "--device",
        "device.json",
        "--format",
        "json",
        "thermometer.sdf.json",
        "thermometer.sdf.json",
        "heartrate.sdf.json",
    ]);
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let entry = &report["result"]["entries"][0];
    assert_eq!(entry["status"], "ambiguous");
    assert_eq!(entry["code"], "scim.target_ambiguous");
    assert_eq!(
        entry["basis"]["id"],
        "draft-ietf-asdf-sdf-protocol-mapping-13"
    );
    assert_eq!(entry["competing"]["roots"], serde_json::json!([1, 2]));
    assert_eq!(entry["competing"]["pointer"], "/sdfThing/thermometer");
}

#[test]
fn an_unreadable_device_emits_the_undetermined_report_in_both_formats() {
    for format in ["human", "json"] {
        let output = run(&[
            "--edition",
            "draft-13",
            "--device",
            "missing-device.json",
            "--format",
            format,
            "thermometer.sdf.json",
        ]);
        assert_eq!(output.status.code(), Some(3), "{output:?}");
        assert!(output.stderr.is_empty());
        let report = String::from_utf8(output.stdout).unwrap();
        assert!(report.contains("draft-13"));
        assert!(report.contains("Cannot read the Device file"));
        assert!(!report.contains("missing-device.json"));
    }
}

#[test]
fn usage_requires_an_explicit_supported_edition_one_local_device_and_model_inputs() {
    for args in [
        &["--device", "device.json", "thermometer.sdf.json"][..],
        &[
            "--edition",
            "draft-14",
            "--device",
            "device.json",
            "thermometer.sdf.json",
        ],
        &["--edition", "draft-13", "thermometer.sdf.json"],
        &["--edition", "draft-13", "--device", "device.json"],
        &[
            "--edition",
            "draft-13",
            "--device",
            "-",
            "thermometer.sdf.json",
        ],
        &[
            "--edition",
            "draft-13",
            "--device",
            "device.json",
            "--",
            "-",
        ],
        &[
            "--edition",
            "draft-13",
            "--device",
            "device.json",
            "--device",
            "second.json",
            "thermometer.sdf.json",
        ],
        &[
            "--edition",
            "draft-13",
            "--device",
            "device.json",
            "--format",
            "sarif",
            "thermometer.sdf.json",
        ],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?} {output:?}");
        assert!(output.stdout.is_empty());
    }
}
