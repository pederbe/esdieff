use std::process::Command;

use serde_json::Value;

#[test]
fn checks_the_upstream_thermometer_against_the_explicit_ble_edition() {
    let output = Command::new(env!("CARGO_BIN_EXE_esdieff"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "check",
            "--protocol-mapping",
            "ble@draft-13",
            "--format",
            "json",
            "tests/fixtures/ietf/thermometer.sdf.json",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["protocol_mapping"]["edition"], "ble@draft-13");
    assert_eq!(report["protocol_mapping"]["scope"], "catalogue");
    assert_eq!(report["protocol_mapping"]["status"], "passed");
    assert_eq!(report["protocol_mapping"]["complete"], true);
    assert_eq!(report["protocol_mapping"]["checked"], 13);
    assert_eq!(report["protocol_mapping"]["errors"], 0);
}

use esdieff::{Assessment, Catalogue, CheckRequest, ProtocolMapping, SourceInput};
use serde_json::json;

fn check(models: &[Value], roots: &[usize], assessment: Assessment) -> Value {
    let contents: Vec<_> = models
        .iter()
        .enumerate()
        .map(|(index, model)| (format!("model-{index}"), serde_json::to_vec(model).unwrap()))
        .collect();
    let inputs: Vec<_> = contents
        .iter()
        .map(|(name, bytes)| SourceInput::supplied(name, bytes))
        .collect();
    let catalogue = Catalogue::from_inputs(&inputs).unwrap();
    let ids: Vec<_> = catalogue.sources().map(|source| source.id()).collect();
    let mut request = CheckRequest::new()
        .assessment(assessment)
        .strict_warnings(true)
        .protocol_mapping(ProtocolMapping::BleDraft13);
    for &root in roots {
        request = request.root(ids[root]);
    }
    let report = catalogue.check(request).unwrap();
    let summary = report.protocol_mapping().unwrap();
    let wire: Value = serde_json::from_str(&report.to_json()).unwrap();
    assert_eq!(
        wire["protocol_mapping"],
        json!({
            "edition": summary.edition().as_str(),
            "scope": summary.scope().as_str(),
            "status": summary.status().as_str(),
            "complete": summary.complete(),
            "checked": summary.checked(),
            "errors": summary.errors(),
        })
    );
    wire
}

fn findings(report: &Value) -> &[Value] {
    report["diagnostics"]["items"].as_array().unwrap()
}

fn finding<'a>(report: &'a Value, code: &str, effective: &str) -> &'a Value {
    findings(report)
        .iter()
        .find(|row| row["code"] == code && row["primary"]["pointer"] == effective)
        .unwrap_or_else(|| panic!("expected {code} at {effective} in {report}"))
}

#[test]
fn settles_closed_property_and_event_maps_and_skips_payload_fields() {
    let model = json!({
        "info": {},
        "sdfProperty": {
            "shared": {"sdfProtocolMap": {"ble": {"serviceID": "1809", "characteristicID": "2A1D"}}},
            "split": {"sdfProtocolMap": {"ble": {
                "read": {"serviceID": "1809", "characteristicID": "2A1D"},
                "write": {"serviceID": "1809", "characteristicID": "2A21"}
            }}},
            "payload": {
                "type": "object",
                "const": {"sdfProtocolMap": {"ble": null}},
                "default": {"sdfProtocolMap": true},
                "properties": {"sdfProtocolMap": {"type": "object"}}
            }
        },
        "sdfEvent": {
            "alert": {"sdfProtocolMap": {"ble": {"type": "gatt", "serviceID": "1809", "characteristicID": "2A1C"}}},
            "present": {"sdfProtocolMap": {"ble": {"type": "advertisements"}}},
            "connected": {"sdfProtocolMap": {"ble": {"type": "connection_events"}}}
        },
        "sdfAction": {"other": {"sdfProtocolMap": {"zigbee": 7}}}
    });
    let report = check(&[model], &[], Assessment::Initial);
    assert_eq!(report["outcome"]["disposition"], "passed", "{report}");
    assert_eq!(report["outcome"]["warnings"], 0);
    assert_eq!(report["protocol_mapping"]["checked"], 5);
    assert_eq!(report["protocol_mapping"]["status"], "passed");
}

#[test]
fn rejects_malformed_containers_members_and_placement_at_effective_locations() {
    let model = json!({
        "info": {},
        "sdfProperty": {
            "container": {"sdfProtocolMap": []},
            "literalNull": {"sdfProtocolMap": {"ble": null}},
            "missingId": {"sdfProtocolMap": {"ble": {"serviceID": "1809"}}},
            "split": {"sdfProtocolMap": {"ble": {"read": {"serviceID": 1809, "characteristicID": "2A1D", "sdfRef": "#/donor"}}}}
        },
        "sdfEvent": {
            "badType": {"sdfProtocolMap": {"ble": {"type": "GATT"}}},
            "extra": {"sdfProtocolMap": {"ble": {"type": "advertisements", "serviceID": "1809"}}}
        },
        "sdfAction": {"write": {"sdfProtocolMap": {"ble": {}}}}
    });
    let report = check(&[model], &[], Assessment::Initial);
    assert_eq!(report["outcome"]["disposition"], "failed");
    assert_eq!(report["outcome"]["complete"], true);
    assert_eq!(report["protocol_mapping"]["errors"], 9);
    assert_eq!(report["protocol_mapping"]["checked"], 7);
    for (code, effective, source) in [
        (
            "protocol_mapping.container",
            "/sdfProperty/container/sdfProtocolMap",
            None,
        ),
        (
            "protocol_mapping.ble_map",
            "/sdfProperty/literalNull/sdfProtocolMap/ble",
            None,
        ),
        (
            "protocol_mapping.ble_missing_member",
            "/sdfProperty/missingId/sdfProtocolMap/ble/characteristicID",
            Some("/sdfProperty/missingId/sdfProtocolMap/ble"),
        ),
        (
            "protocol_mapping.ble_missing_member",
            "/sdfProperty/split/sdfProtocolMap/ble/write",
            Some("/sdfProperty/split/sdfProtocolMap/ble"),
        ),
        (
            "protocol_mapping.ble_identifier",
            "/sdfProperty/split/sdfProtocolMap/ble/read/serviceID",
            None,
        ),
        (
            "protocol_mapping.ble_extra_member",
            "/sdfProperty/split/sdfProtocolMap/ble/read/sdfRef",
            None,
        ),
        (
            "protocol_mapping.ble_event_type",
            "/sdfEvent/badType/sdfProtocolMap/ble/type",
            None,
        ),
        (
            "protocol_mapping.ble_extra_member",
            "/sdfEvent/extra/sdfProtocolMap/ble/serviceID",
            None,
        ),
        (
            "protocol_mapping.ble_placement",
            "/sdfAction/write/sdfProtocolMap/ble",
            None,
        ),
    ] {
        let row = finding(&report, code, effective);
        assert_eq!(row["severity"], "error");
        assert_eq!(row["primary"]["kind"], "effective");
        assert_eq!(row["related"][0]["pointer"], source.unwrap_or(effective));
        assert_eq!(
            row["basis"]["id"],
            "draft-ietf-asdf-sdf-protocol-mapping-13"
        );
    }
}

fn donor(mapping: Value) -> Value {
    json!({
        "info": {},
        "namespace": {"shared": "https://example.com/ble"},
        "defaultNamespace": "shared",
        "sdfProperty": {"donor": {"sdfProtocolMap": {"ble": mapping}}}
    })
}

fn consumer(mapping: Value) -> Value {
    json!({
        "info": {},
        "namespace": {"base": "https://example.com/ble"},
        "sdfProperty": {"reading": {
            "sdfRef": "base:#/sdfProperty/donor",
            "sdfProtocolMap": {"ble": mapping}
        }}
    })
}

#[test]
fn composition_inherits_partial_overrides_and_points_to_authored_deletions() {
    let donor = donor(json!({"serviceID": "1809", "characteristicID": "2A1D"}));
    let updates = [
        (json!({"characteristicID": "2A21"}), "passed", 1),
        (json!(null), "not_applicable", 0),
        (json!({"characteristicID": null}), "failed", 1),
    ];
    for (patch, status, checked) in updates {
        let model = consumer(patch);
        let bytes = serde_json::to_string(&model).unwrap();
        let report = check(&[donor.clone(), model], &[1], Assessment::Initial);
        assert_eq!(report["protocol_mapping"]["status"], status, "{report}");
        assert_eq!(report["protocol_mapping"]["scope"], "selected");
        assert_eq!(report["protocol_mapping"]["checked"], checked);
        assert_eq!(report["request"]["scope"]["dependencies"], json!([1]));
        if status == "failed" {
            let pointer = "/sdfProperty/reading/sdfProtocolMap/ble/characteristicID";
            let row = finding(&report, "protocol_mapping.ble_missing_member", pointer);
            let source = &row["related"][0];
            assert_eq!(source["source_id"], 2);
            assert_eq!(source["pointer"], pointer);
            let start = source["span"][0].as_u64().unwrap() as usize;
            let end = source["span"][1].as_u64().unwrap() as usize;
            assert_eq!(&bytes[start..end], "null");
        }
    }
}

#[test]
fn an_external_donor_is_checked_independently_only_in_the_requested_scope() {
    let models = [
        donor(json!({"serviceID": "1809"})),
        consumer(json!({"characteristicID": "2A21"})),
    ];
    let report = check(&models, &[1], Assessment::Initial);
    assert_eq!(report["outcome"]["disposition"], "passed", "{report}");
    assert_eq!(report["outcome"]["warnings"], 0);
    assert_eq!(report["protocol_mapping"]["checked"], 1);
    assert_eq!(report["request"]["scope"]["dependencies"], json!([1]));
    for roots in [&[][..], &[0, 1][..]] {
        let report = check(&models, roots, Assessment::Initial);
        assert_eq!(report["outcome"]["disposition"], "failed", "{report}");
        assert_eq!(report["protocol_mapping"]["checked"], 2);
        assert_eq!(report["protocol_mapping"]["errors"], 1);
        finding(
            &report,
            "protocol_mapping.ble_missing_member",
            "/sdfProperty/donor/sdfProtocolMap/ble/characteristicID",
        );
    }
}

#[test]
fn a_selected_root_checks_unused_definitions_and_keeps_unfinished_branches() {
    let mut model = json!({
        "info": {},
        "sdfObject": {"consumer": {"sdfProperty": {"p": {"sdfRef": "#/sdfProperty/missing"}}}},
        "sdfProperty": {"unused": {"sdfProtocolMap": {"ble": {"serviceID": "1809"}}}}
    });
    let report = check(&[model.clone()], &[0], Assessment::Initial);
    assert_eq!(report["outcome"]["disposition"], "failed", "{report}");
    assert_eq!(report["outcome"]["complete"], false);
    assert_eq!(report["protocol_mapping"]["complete"], false);
    assert_eq!(report["protocol_mapping"]["status"], "failed");
    assert_eq!(report["protocol_mapping"]["checked"], 1);
    assert_eq!(report["protocol_mapping"]["errors"], 1);
    assert!(
        findings(&report)
            .iter()
            .any(|row| row["code"] == "reference.unavailable")
    );
    model.as_object_mut().unwrap().remove("sdfProperty");
    let report = check(&[model], &[0], Assessment::Initial);
    assert_eq!(report["outcome"]["disposition"], "undetermined", "{report}");
    assert_eq!(report["protocol_mapping"]["status"], "undetermined");
    assert_eq!(report["protocol_mapping"]["complete"], false);
    assert_eq!(report["protocol_mapping"]["checked"], 0);
}

#[test]
fn an_unresolved_direct_item_does_not_make_the_ble_check_incomplete() {
    let model = json!({
        "info": {},
        "sdfProperty": {"p": {
            "type": "array",
            "items": {"sdfRef": "#/sdfData/absent"},
            "sdfProtocolMap": {"ble": {"serviceID": "1809", "characteristicID": "2A1D"}}
        }}
    });
    let report = check(&[model], &[], Assessment::Initial);
    assert_eq!(report["outcome"]["disposition"], "undetermined");
    assert_eq!(report["protocol_mapping"]["status"], "passed");
    assert_eq!(report["protocol_mapping"]["complete"], true);
    assert_eq!(report["protocol_mapping"]["checked"], 1);
}

#[test]
fn shared_ble_mapping_does_not_repeat_in_data_alternatives() {
    for (selector, alternatives, assessment) in [
        ("enum", json!(["one", "two"]), Assessment::Initial),
        (
            "sdfChoice",
            json!({"plain": {}, "nested": {"enum": ["one", "two"]}}),
            Assessment::FullBaseline,
        ),
    ] {
        let mut model = json!({
            "info": {},
            "sdfProperty": {"p": {
                "type": "string",
                "sdfProtocolMap": {"ble": {"serviceID": "1809", "characteristicID": "2A1D"}}
            }}
        });
        model["sdfProperty"]["p"][selector] = alternatives;
        let report = check(&[model.clone()], &[], assessment);
        assert_eq!(report["outcome"]["disposition"], "passed", "{report}");
        assert_eq!(report["outcome"]["warnings"], 0);
        assert_eq!(report["protocol_mapping"]["checked"], 1);
        model["sdfProperty"]["p"]["sdfProtocolMap"]["zigbee"] = json!(7);
        let mixed = check(&[model], &[], assessment);
        assert_eq!(mixed["outcome"]["warnings"], 0, "{mixed}");
        assert_eq!(mixed["outcome"]["notices"], 1, "{mixed}");
        assert_eq!(mixed["protocol_mapping"]["checked"], 1);
    }
}

#[test]
fn local_and_referenced_data_alternative_maps_keep_their_existing_findings() {
    let model = json!({
        "info": {},
        "sdfData": {"Library": {"sdfProtocolMap": {"vendor": true}}},
        "sdfProperty": {
            "Shared": {
                "type": "string",
                "sdfProtocolMap": {"ble": {"serviceID": "1809", "characteristicID": "2A1D"}},
                "sdfChoice": {
                    "local": {"sdfProtocolMap": {"vendor": true}},
                    "plain": {}
                }
            },
            "Referenced": {
                "type": "string",
                "sdfChoice": {"import": {"sdfRef": "#/sdfData/Library"}}
            }
        }
    });
    let report = check(&[model], &[], Assessment::Initial);
    assert_eq!(report["outcome"]["disposition"], "failed", "{report}");
    assert_eq!(report["protocol_mapping"]["checked"], 1);
    assert_eq!(report["protocol_mapping"]["status"], "passed");
    for pointer in [
        "/sdfProperty/Shared/sdfChoice/local/sdfProtocolMap",
        "/sdfProperty/Referenced/sdfChoice/import/sdfProtocolMap",
    ] {
        finding(&report, "quality.unfamiliar", pointer);
    }
    assert!(!findings(&report).iter().any(|row| {
        row["primary"]["pointer"] == "/sdfProperty/Shared/sdfChoice/plain/sdfProtocolMap"
    }));
}

#[test]
fn full_coverage_retains_unsupported_siblings_and_critical_feature_deferral() {
    let mut mixed = json!({
        "info": {},
        "sdfProperty": {"p": {"type": "string", "sdfProtocolMap": {
            "ble": {"serviceID": "1809", "characteristicID": "2A1D"},
            "zigbee": {"unknown": true}
        }}}
    });
    let mixed_report = check(&[mixed.clone()], &[], Assessment::FullBaseline);
    assert_eq!(mixed_report["protocol_mapping"]["status"], "passed");
    assert_eq!(mixed_report["outcome"]["warnings"], 0);
    assert_eq!(mixed_report["outcome"]["disposition"], "undetermined");
    finding(
        &mixed_report,
        "extension.optional_unsupported",
        "/sdfProperty/p/sdfProtocolMap/zigbee",
    );
    mixed["sdfProperty"]["p"]["sdfProtocolMap"]
        .as_object_mut()
        .unwrap()
        .remove("zigbee");
    let only_ble = check(&[mixed.clone()], &[], Assessment::FullBaseline);
    assert_eq!(only_ble["outcome"]["disposition"], "passed", "{only_ble}");
    assert_eq!(only_ble["coverage"]["requirements"]["total"], 54);
    assert_eq!(only_ble["outcome"]["notices"], 0);
    mixed["sdfProperty"]["p"]["unfamiliarQuality"] = json!(true);
    let strict = check(&[mixed.clone()], &[], Assessment::Initial);
    assert_eq!(strict["protocol_mapping"]["status"], "passed");
    assert_eq!(strict["outcome"]["disposition"], "failed");
    finding(
        &strict,
        "quality.unfamiliar",
        "/sdfProperty/p/unfamiliarQuality",
    );
    mixed["info"]["features"] = json!(["acme"]);
    mixed["sdfProperty"]["p"]["sdfProtocolMap"]["ble"] = Value::Null;
    let critical = check(&[mixed], &[], Assessment::FullBaseline);
    assert_eq!(critical["protocol_mapping"]["status"], "undetermined");
    assert_eq!(critical["outcome"]["disposition"], "undetermined");
    assert_eq!(critical["outcome"]["errors"], 0);
    assert!(
        findings(&critical)
            .iter()
            .any(|row| row["code"] == "extension.critical_unsupported")
    );
}
