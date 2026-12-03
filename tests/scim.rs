use esdieff::{
    Catalogue, Disposition, ScimEdition, ScimRequest, ScimResult, ScimStatus, SourceInput,
};
use serde_json::{Value, json};

const DEVICE: &str = "urn:ietf:params:scim:schemas:core:2.0:Device";
const EXT: &str = "urn:ietf:params:scim:schemas:extension:sdf:2.0:Device";
const THING: &str = "https://example.com/thermometer#/sdfThing/thermometer";
const MODEL: &[u8] = include_bytes!("../examples/scim-device/thermometer.sdf.json");

fn check<'a>(catalogue: &'a Catalogue, device: Value) -> ScimResult<'a> {
    check_bytes(catalogue, device.to_string().as_bytes())
}

fn check_bytes<'a>(catalogue: &'a Catalogue, device: &[u8]) -> ScimResult<'a> {
    catalogue
        .check_scim(ScimRequest::new(ScimEdition::Draft13, device))
        .unwrap()
}

fn extension(sdf: Value) -> Value {
    json!({"schemas": [DEVICE, EXT], EXT: {"sdf": sdf}})
}

#[test]
fn absent_extension_is_complete_and_projected_links_are_undetermined() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::failed("unrelated")]).unwrap();
    let result = check(&catalogue, json!({"schemas": [DEVICE]}));
    assert_eq!(result.disposition(), Disposition::Passed);
    assert_eq!(result.link_counts().total, 0);
    assert_eq!(result.entries().len(), 0);

    for device in [
        json!({"schemas": [DEVICE, EXT]}),
        json!({"schemas": [DEVICE, EXT], EXT: {}}),
        extension(Value::Null),
        extension(json!([])),
    ] {
        let result = check(&catalogue, device);
        assert_eq!(result.disposition(), Disposition::Undetermined);
        assert_eq!(result.link_counts().total, 0);
        let entry = result.entries().next().unwrap();
        assert_eq!(entry.status(), ScimStatus::Unavailable);
        assert!(entry.pointer().starts_with(&format!("/{EXT}")));
    }
}

#[test]
fn device_shape_errors_are_located() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    for (device, pointer) in [
        (json!([{}]), String::new()),
        (json!({}), "/schemas".into()),
        (json!({"schemas": []}), "/schemas".into()),
        (json!({"schemas": ["urn:other:schema"]}), "/schemas".into()),
        (
            json!({"schemas": [DEVICE, "relative"]}),
            "/schemas/1".into(),
        ),
        (json!({"schemas": [DEVICE, 1]}), "/schemas/1".into()),
        (
            json!({"schemas": [DEVICE, "urn:test:new", "urn:test:new"]}),
            "/schemas/2".into(),
        ),
        (json!({"schemas": [DEVICE], EXT: {}}), format!("/{EXT}")),
        (
            json!({"schemas": [DEVICE, EXT], EXT: null}),
            format!("/{EXT}"),
        ),
        (extension(json!(THING)), format!("/{EXT}/sdf")),
        (extension(json!({})), format!("/{EXT}/sdf")),
    ] {
        let result = check(&catalogue, device);
        assert_eq!(result.disposition(), Disposition::Failed);
        let entry = result.entries().next().unwrap();
        assert_eq!(entry.status(), ScimStatus::Invalid);
        assert_eq!(entry.pointer(), pointer);
    }
    for bytes in [b"[".as_slice(), b"\xff", br#"{"schemas":[],"schemas":[]}"#] {
        assert_eq!(
            check_bytes(&catalogue, bytes).disposition(),
            Disposition::Failed
        );
    }
}

#[test]
fn scim_attribute_names_fold_but_link_values_and_urn_suffixes_are_exact() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let ext = EXT.replacen("urn:ietf:", "URN:IeTf:", 1);
    let core = DEVICE.replacen("urn:ietf:", "UrN:IETF:", 1);
    let result = check(
        &catalogue,
        json!({
            "SChemas": [core, ext],
            ext.clone(): {"SdF": [THING, THING, "https://EXAMPLE.com/thermometer#/sdfThing/thermometer"]}
        }),
    );
    assert_eq!(result.link_counts().matched, 2);
    assert_eq!(result.link_counts().undetermined, 1);
    let entries: Vec<_> = result.entries().collect();
    assert_eq!(entries[0].pointer(), format!("/{ext}/SdF/0"));
    assert_eq!(entries[1].pointer(), format!("/{ext}/SdF/1"));
    assert_eq!(entries[2].status(), ScimStatus::Missing);

    for device in [
        json!({"schemas": [DEVICE, core]}),
        json!({"schemas": [DEVICE], "Schemas": [DEVICE]}),
        json!({"schemas": [DEVICE, EXT, ext]}),
        json!({"schemas": [DEVICE, EXT], EXT: {}, ext: {}}),
        json!({"schemas": [DEVICE, EXT], EXT: {"sdf": [], "SDF": []}}),
        json!({"schemas": [DEVICE.replace("Device", "device")]}),
    ] {
        assert_eq!(check(&catalogue, device).disposition(), Disposition::Failed);
    }
}

#[test]
fn unsupported_links_do_not_hide_independent_definite_errors_or_matches() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let links = json!([
        null,
        THING,
        "not a URI",
        "https://redacted.example/a#%2f%FF",
        "https://redacted.example/a#/%FF",
        "https://redacted.example/a#%2f~2",
        "https://redacted.example/a#bad%0",
        "./redacted#/thing",
        "https://redacted.example/a",
        "https://redacted.example/a#",
        "https://redacted.example/a#opaque%FF",
        "https://example.com/thermometer#%2FsdfThing%2Fthermometer",
    ]);
    let result = check(&catalogue, extension(links));
    use ScimStatus::*;
    assert_eq!(
        result.entries().map(|e| e.status()).collect::<Vec<_>>(),
        [
            Invalid,
            Matched,
            Invalid,
            Invalid,
            Invalid,
            Invalid,
            Invalid,
            Unsupported,
            Unsupported,
            Unsupported,
            Unsupported,
            Matched,
        ]
    );
    assert_eq!(result.disposition(), Disposition::Failed);
    assert!(!result.complete());
    assert_eq!(result.link_counts().matched, 2);
    assert_eq!(result.link_counts().invalid, 6);
    assert_eq!(result.link_counts().undetermined, 4);
}

#[test]
fn path_references_are_composed_and_the_target_chain_need_not_settle() {
    let model = br##"{
        "namespace":{"n":"https://example.org/model"},"defaultNamespace":"n",
        "sdfThing":{
            "Base":{"sdfObject":{
               "keep":{"sdfRef":"#/sdfObject/Missing"},
               "remove":{},
               "bad":37
            }},
            "Device":{"sdfRef":"#/sdfThing/Base","sdfObject":{"remove":null}},
            "Blocked":{"sdfRef":"#/sdfThing/Unknown"}
        },
        "sdfData":{"Count":{"type":"number"}}
    }"##;
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", model)]).unwrap();
    let result = check(
        &catalogue,
        extension(json!([
            "https://example.org/model#/sdfThing/Device/sdfObject/keep",
            "https://example.org/model#/sdfThing/Device/sdfObject/remove",
            "https://example.org/model#/sdfThing/Device/sdfObject/bad",
            "https://example.org/model#/sdfThing/Blocked/sdfObject/unknown",
            "https://example.org/model#/sdfData/Count",
            "https://example.org/model#/sdfThing/Blocked"
        ])),
    );
    use ScimStatus::*;
    let entries: Vec<_> = result.entries().collect();
    assert_eq!(
        entries.iter().map(|e| e.status()).collect::<Vec<_>>(),
        [
            Matched,
            Missing,
            Unavailable,
            Unavailable,
            Unsupported,
            Matched,
        ]
    );
    assert_eq!(
        entries[0].target().unwrap().pointer(),
        "/sdfThing/Device/sdfObject/keep"
    );
    assert_eq!(entries[4].target().unwrap().pointer(), "/sdfData/Count");
}

#[test]
fn a_unique_match_requires_enough_evidence_from_every_possible_contributor() {
    let same_namespace = br#"{"namespace":{"n":"https://example.com/thermometer"},"defaultNamespace":"n","sdfThing":{"another":{}}}"#;
    let other_namespace = br#"{"namespace":{"n":"https://other.example/"},"defaultNamespace":"n","sdfThing":{"thermometer":{}}}"#;
    for (inputs, status) in [
        (
            vec![SourceInput::supplied("different-target", same_namespace)],
            ScimStatus::Missing,
        ),
        (
            vec![
                SourceInput::supplied("model", MODEL),
                SourceInput::supplied("different-target", same_namespace),
            ],
            ScimStatus::Matched,
        ),
        (
            vec![
                SourceInput::supplied("model", MODEL),
                SourceInput::supplied("different-namespace", other_namespace),
            ],
            ScimStatus::Matched,
        ),
        (
            vec![
                SourceInput::supplied("model", MODEL),
                SourceInput::supplied("second", MODEL),
            ],
            ScimStatus::Ambiguous,
        ),
        (
            vec![
                SourceInput::supplied("model", MODEL),
                SourceInput::failed("unreadable"),
            ],
            ScimStatus::Unavailable,
        ),
        (
            vec![
                SourceInput::supplied("model", MODEL),
                SourceInput::supplied("malformed", b"{"),
            ],
            ScimStatus::Unavailable,
        ),
    ] {
        let catalogue = Catalogue::from_inputs(&inputs).unwrap();
        let result = check(&catalogue, extension(json!([THING])));
        assert_eq!(result.entries().next().unwrap().status(), status);
    }
}

#[test]
fn reports_and_typed_entries_exclude_device_values() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let mut device = extension(json!([
        "https://secret-user:secret-password@example.com/private-customer#/sdfThing/secret-model",
        "invalid secret-link",
        {"token": "secret-nonstring"},
        THING
    ]));
    device["serialNumber"] = json!("secret-serial");
    let result = check(&catalogue, device);
    for rendered in [
        result.to_json(),
        result.to_human(),
        format!("{:?}", result.entries().collect::<Vec<_>>()),
    ] {
        assert!(!rendered.contains("secret-"), "{rendered}");
        assert!(!rendered.contains("private-customer"), "{rendered}");
        assert!(!rendered.contains(THING), "{rendered}");
    }
    assert_eq!(result.link_counts().matched, 1);
}

#[test]
fn report_omission_preserves_all_link_counts_and_the_last_failure() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let mut links = vec![json!("#opaque"); 60_000];
    links.push(json!(false));
    let result = check(&catalogue, extension(json!(links)));
    assert!(result.entries_omitted() > 0);
    assert_eq!(
        result.entries().len() as u32 + result.entries_omitted(),
        60_001
    );
    assert_eq!(result.link_counts().total, 60_001);
    assert_eq!(result.link_counts().invalid, 1);
    assert_eq!(result.link_counts().undetermined, 60_000);
    assert_eq!(result.disposition(), Disposition::Failed);
    assert!(!result.complete());
    assert!(result.to_json().len() <= 8 * 1024 * 1024);
    assert!(result.to_human().len() <= 8 * 1024 * 1024);
}

#[test]
fn oversized_pointer_is_undetermined_and_other_links_are_still_checked() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let long = format!(
        "https://example.com/thermometer#/sdfThing/{}",
        "x".repeat(8192)
    );
    let result = check(&catalogue, extension(json!([long, THING])));
    assert_eq!(
        result.entries().map(|e| e.status()).collect::<Vec<_>>(),
        [ScimStatus::Limited, ScimStatus::Matched,]
    );
}

#[test]
fn malformed_group_on_the_target_path_is_unavailable_evidence() {
    let model = br#"{
        "namespace":{"n":"https://example.com/thermometer"},"defaultNamespace":"n",
        "sdfThing":[]
    }"#;
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", model)]).unwrap();
    let result = check(&catalogue, extension(json!([THING])));
    assert_eq!(
        result.entries().next().unwrap().status(),
        ScimStatus::Unavailable
    );
}

#[test]
fn the_link_work_limit_is_shared_and_preserves_a_later_shape_error() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let opaque = format!("https://example.org/#opaque{}", "x".repeat(4096));
    let mut links = vec![json!(opaque); 320];
    links.extend([json!(THING), Value::Null]);
    let result = check(&catalogue, extension(json!(links)));
    assert_eq!(result.disposition(), Disposition::Failed);
    assert!(!result.complete());
    assert_eq!(result.link_counts().total, 322);
    assert_eq!(result.link_counts().invalid, 1);
    assert_eq!(
        result.entries().next().unwrap().status(),
        ScimStatus::Unsupported
    );
    let tail: Vec<_> = result
        .entries()
        .skip(320)
        .map(|entry| entry.status())
        .collect();
    assert_eq!(tail, [ScimStatus::Limited, ScimStatus::Invalid]);
}

#[test]
fn limited_device_and_model_inputs_do_not_establish_a_match() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let max = 4 * 1024 * 1024;
    let mut bytes = extension(json!([THING])).to_string().into_bytes();
    bytes.resize(max + 1, b' ');
    let result = check_bytes(&catalogue, &bytes);
    assert_eq!(result.disposition(), Disposition::Undetermined);
    assert_eq!(
        result.entries().next().unwrap().status(),
        ScimStatus::Limited
    );

    let mut possible_model = MODEL.to_vec();
    possible_model.resize(max, b' ');
    possible_model.push(b'!');
    let catalogue = Catalogue::from_inputs(&[
        SourceInput::supplied("model", MODEL),
        SourceInput::supplied("limited", &possible_model),
    ])
    .unwrap();
    let result = check(&catalogue, extension(json!([THING])));
    assert_eq!(
        result.entries().next().unwrap().status(),
        ScimStatus::Unavailable
    );
}

#[test]
fn an_undecodable_json_string_leaves_its_check_incomplete() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    let device =
        format!(r#"{{"schemas":["{DEVICE}","{EXT}"],"{EXT}":{{"sdf":["\uD800","{THING}"]}}}}"#);
    let result = check_bytes(&catalogue, device.as_bytes());
    assert_eq!(result.disposition(), Disposition::Undetermined);
    let entry = result.entries().next().unwrap();
    assert_eq!(entry.code(), "input.unicode_unavailable");
    assert_eq!(entry.status(), ScimStatus::Unavailable);
    assert_eq!(result.link_counts().matched, 1);

    let device = format!(r#"{{"schemas":["{DEVICE}","\uD800"]}}"#);
    let result = check_bytes(&catalogue, device.as_bytes());
    assert_eq!(result.disposition(), Disposition::Undetermined);
    let entry = result.entries().next().unwrap();
    assert_eq!(entry.code(), "input.unicode_unavailable");
    assert_eq!(entry.pointer(), "/schemas/1");
}

#[test]
fn malformed_schema_entries_still_fail_when_another_schema_is_undecodable() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", MODEL)]).unwrap();
    for (items, invalid_index, unavailable_index) in
        [(r#""\uD800", false"#, 2, 1), (r#"false, "\uD800""#, 1, 2)]
    {
        let device = format!(r#"{{"schemas":["{DEVICE}", {items}]}}"#);
        let result = check_bytes(&catalogue, device.as_bytes());
        assert_eq!(result.disposition(), Disposition::Failed);
        assert!(!result.complete());
        let entries: Vec<_> = result.entries().collect();
        assert_eq!(entries.len(), 2);
        assert!(
            entries
                .iter()
                .any(|entry| entry.status() == ScimStatus::Invalid
                    && entry.pointer() == format!("/schemas/{invalid_index}"))
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.status() == ScimStatus::Unavailable
                    && entry.pointer() == format!("/schemas/{unavailable_index}"))
        );
    }
}

#[test]
fn an_effective_coordinate_records_relocation_only_when_it_changes_selection() {
    let model = br##"{
        "namespace":{"n":"https://example.test/"},"defaultNamespace":"n",
        "sdfThing":{
            "Base":{"sdfObject":{"keep":{},"remove":{}}},
            "Device":{"sdfRef":"#/sdfThing/Base","sdfObject":{"remove":null}}
        }
    }"##;
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("model", model)]).unwrap();
    for (name, status, used) in [
        ("keep", ScimStatus::Matched, true),
        ("remove", ScimStatus::Missing, true),
        ("never", ScimStatus::Missing, false),
    ] {
        let link = format!("https://example.test/#/sdfThing/Device/sdfObject/{name}");
        let result = check(&catalogue, extension(json!([link])));
        assert_eq!(result.entries().next().unwrap().status(), status);
        let json: Value = serde_json::from_str(&result.to_json()).unwrap();
        let interpretations = json["baseline"]["interpretations"].as_array().unwrap();
        assert_eq!(
            interpretations.contains(&json!("copied-reference-relocation/1")),
            used,
            "{name}"
        );
    }
}
