//! Human styling preserves the independent facts in ADR 0011 and ADR 0013.
mod cli_color_support;
use cli_color_support::{assert_presents, closed_stdout, run};
use esdieff::{
    Assessment, Catalogue, CheckRequest, Disposition, HumanStyle, InspectRequest, SampleKind,
    SampleRequest, SourceInput, View,
};

struct InputFile(std::path::PathBuf);
impl InputFile {
    fn new(bytes: &[u8]) -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "esdieff-report-color-{}-{}.json",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, bytes).unwrap();
        Self(path)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}
impl Drop for InputFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn styled(report: &esdieff::Report<'_>) -> String {
    let default = report.to_human();
    assert!(!default.contains('\x1b'));
    assert_eq!(default, report.to_human_with_style(HumanStyle::Plain));
    let output = report.to_human_with_style(HumanStyle::Ansi);
    assert_presents(output.as_bytes(), default.as_bytes());
    output
}

#[test]
fn outcomes_coverage_and_severities_retain_their_independent_roles() {
    for strict in [false, true] {
        let catalogue =
            Catalogue::from_inputs(&[SourceInput::supplied("passed error", b"{}")]).unwrap();
        let report = catalogue
            .check(CheckRequest::new().strict_warnings(strict))
            .unwrap();
        assert!(report.outcome().complete());
        let output = styled(&report);
        assert!(output.starts_with(if strict {
            "\x1b[1;38;2;255;92;87m✗ \x1b[0m\x1b[1;38;2;189;147;249mEsdieff:\x1b[0m \x1b[1;38;2;255;92;87mfailed\x1b[0m\n"
        } else {
            "\x1b[1;38;2;90;247;142m✔ \x1b[0m\x1b[1;38;2;189;147;249mEsdieff:\x1b[0m \x1b[1;38;2;90;247;142mpassed\x1b[0m\n"
        }));
        // Each finding starts after a blank line, and counts share one middle-dot list with
        // gray labels.
        assert!(
            output.contains("\n\n\x1b[1;38;2;243;156;18m⚠ warning\x1b[0m metadata.info_absent: ")
        );
        assert!(output.contains(
            " · \x1b[38;2;112;120;140mwarnings:\x1b[0m \x1b[1;38;2;243;156;18m1\x1b[0m · "
        ));
        assert!(output.contains("\x1b[38;2;112;120;140mErrors:\x1b[0m 0 · "));
        assert!(
            output.contains(
                "\x1b[38;2;112;120;140mRecorded RFC 9880 model coverage:\x1b[0m partial\n"
            )
        );
        // Request metadata is muted as whole lines, keeping its plain separators.
        assert!(output.contains(concat!(
            "\n\x1b[38;2;112;120;140mBaseline: rfc9880/base-1 (RFC 9880)\x1b[0m\n",
            "\x1b[38;2;112;120;140mAcceptance restrictions: A001, A002; strict warnings: ",
        )));
        assert!(output.contains("[\"passed error\"]"));
        assert!(!output.contains("\x1b[1;38;2;90;247;142massessed"));
        assert!(!output.contains("\x1b[1;38;2;90;247;142mnot_applicable"));
        for condition in report.diagnostics().conditions() {
            let sequence = match condition.severity() {
                esdieff::Severity::Error => "\x1b[1;38;2;255;92;87m✗ ",
                esdieff::Severity::Warning | esdieff::Severity::Incomplete => {
                    "\x1b[1;38;2;243;156;18m⚠ "
                }
                esdieff::Severity::Notice => "\x1b[38;2;92;184;255m▶ ",
                _ => unreachable!(),
            };
            let severity = match condition.severity() {
                esdieff::Severity::Error => "error",
                esdieff::Severity::Warning => "warning",
                esdieff::Severity::Notice => "notice",
                esdieff::Severity::Incomplete => "incomplete",
                _ => unreachable!(),
            };
            assert!(output.contains(&format!(
                "{sequence}{severity}\x1b[0m {}: ",
                condition.code()
            )));
        }
    }
    let catalogue = Catalogue::from_inputs(&[
        SourceInput::supplied("bad", b"[]"),
        SourceInput::failed("missing"),
    ])
    .unwrap();
    let report = catalogue.check(CheckRequest::new()).unwrap();
    assert_eq!(report.outcome().disposition(), Disposition::Failed);
    assert!(!report.outcome().complete());
    let output = styled(&report);
    assert!(output.starts_with("\x1b[1;38;2;255;92;87m✗ \x1b[0m"));
    assert!(output.contains(" \x1b[1;38;2;255;92;87mfailed\x1b[0m\n"));
    assert!(
        output
            .contains("\x1b[38;2;112;120;140mComplete:\x1b[0m \x1b[1;38;2;243;156;18mfalse\x1b[0m")
    );
    let diagnostics = report.diagnostics();
    let error = diagnostics
        .conditions()
        .find(|condition| condition.severity() == esdieff::Severity::Error)
        .unwrap();
    assert!(output.contains(&format!(
        "\x1b[1;38;2;255;92;87m✗ error\x1b[0m {}",
        error.code()
    )));
}

#[test]
fn assessment_completion_is_plain_even_when_completed_work_has_errors() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied(
        "m",
        br#"{"info":{},"sdfData":{"D":{"unit":"urn:ietf:params:unit:Cel"}}}"#,
    )])
    .unwrap();
    let report = catalogue
        .check(CheckRequest::new().assessment(Assessment::FullBaseline))
        .unwrap();
    let output = styled(&report);
    assert_eq!(report.outcome().disposition(), Disposition::Failed);
    assert!(output.contains(" unit-spelling/1: assessed\n"));
    assert!(!output.contains("\x1b[1;38;2;90;247;142massessed"));
    assert!(!output.contains("\x1b[1;38;2;90;247;142mcomplete"));
}

#[test]
fn notice_codes_and_unfinished_requiredness_keep_their_separate_roles() {
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied(
        "m",
        br#"{"sdfObject":{"O":{"sdfRequired":["missing"]}}}"#,
    )])
    .unwrap();
    let report = catalogue
        .inspect(
            InspectRequest::new(catalogue.source_id("m").unwrap(), "/sdfObject/O")
                .required_declarations(true),
        )
        .unwrap();
    let output = styled(&report);
    assert!(output.contains("\x1b[38;2;92;184;255m▶ notice\x1b[0m required.target_missing: "));
    assert!(output.contains("\x1b[38;2;112;120;140mRequired declarations:\x1b[0m"));
}

#[test]
fn source_and_effective_inspection_keep_payload_names_and_exact_values_plain() {
    let text = br#"{"info":{},"sdfData":{"passed":{"type":"number","const":1.000e+200,"description":"failed error warning passed"}}}"#;
    let catalogue = Catalogue::from_inputs(&[SourceInput::supplied("error passed", text)]).unwrap();
    let id = catalogue.source_id("error passed").unwrap();
    for view in [View::Source, View::Effective] {
        let report = catalogue
            .inspect(InspectRequest::new(id, "/sdfData/passed").view(view))
            .unwrap();
        let output = styled(&report);
        assert!(output.contains("\x1b[1;38;2;189;147;249mInspection\x1b[0m"));
        assert!(output.contains("{\"type\":\"number\",\"const\":1.000e+200,\"description\":\"failed error warning passed\"}"));
        assert!(output.contains("\"/sdfData/passed\""));
    }
    let unavailable = Catalogue::from_inputs(&[SourceInput::failed("missing")]).unwrap();
    let report = unavailable
        .inspect(InspectRequest::new(
            unavailable.source_id("missing").unwrap(),
            "",
        ))
        .unwrap();
    assert_eq!(report.outcome().disposition(), Disposition::Undetermined);
    let output = styled(&report);
    assert!(output.starts_with("\x1b[1;38;2;243;156;18m⚠ \x1b[0m"));
    assert!(output.contains("\x1b[1;38;2;243;156;18mundetermined\x1b[0m"));
}

#[test]
fn samples_style_admission_without_turning_assessed_or_inapplicable_into_validity() {
    for (input, admission, disposition, (sequence, mark)) in [
        (
            Some(b"2".as_slice()),
            "admitted",
            Disposition::Passed,
            ("\x1b[1;38;2;90;247;142m", "✔ "),
        ),
        (
            Some(b"0".as_slice()),
            "rejected",
            Disposition::Failed,
            ("\x1b[1;38;2;255;92;87m", "✗ "),
        ),
        (
            None,
            "undetermined",
            Disposition::Undetermined,
            ("\x1b[1;38;2;243;156;18m", "⚠ "),
        ),
    ] {
        let model = br#"{"info":{},"sdfData":{"passed":{"type":"integer","minimum":1}}}"#;
        let sample = input
            .map_or_else(
                || SourceInput::failed("sample"),
                |bytes| SourceInput::supplied("sample", bytes),
            )
            .sample();
        let catalogue =
            Catalogue::from_inputs(&[SourceInput::supplied("model", model), sample]).unwrap();
        let report = catalogue
            .check_sample(
                SampleRequest::new(
                    catalogue.source_id("model").unwrap(),
                    SampleKind::Data,
                    "/sdfData/passed",
                )
                .sample(catalogue.source_id("sample").unwrap()),
            )
            .unwrap();
        assert_eq!(report.outcome().disposition(), disposition);
        let output = styled(&report);
        // The admission's symbol starts the sample line; the admission keeps its colour.
        assert!(output.starts_with(&format!(
            "{sequence}{mark}\x1b[0m\x1b[38;2;112;120;140mSample\x1b[0m "
        )));
        assert!(output.contains(&format!("{sequence}{admission}\x1b[0m · context ")));
        assert!(!output.contains("\x1b[1;38;2;90;247;142massessed"));
        assert!(!output.contains("\x1b[1;38;2;90;247;142mnot_applicable"));
        assert!(output.contains("Sample area"));
    }
}

#[test]
fn color_modes_preserve_reports_and_json_for_all_three_commands() {
    let model =
        InputFile::new(br#"{"info":{},"sdfData":{"passed":{"type":"integer","minimum":1}}}"#);
    let sample = InputFile::new(b"0");
    let admitted = InputFile::new(b"2");
    let bad = InputFile::new(b"[]");
    let duplicate = InputFile::new(br#"{"x":1,"x":2}"#);
    let missing = InputFile::new(b"");
    std::fs::remove_file(&missing.0).unwrap();
    let broken_ref =
        InputFile::new(br##"{"info":{},"sdfData":{"passed":{"sdfRef":"#/sdfData/missing"}}}"##);
    for (args, exit) in [
        (vec!["check", model.path()], 0),
        (vec!["check", bad.path()], 1),
        (vec!["check", missing.path()], 3),
        (
            vec![
                "inspect",
                "--document",
                model.path(),
                "--pointer",
                "/sdfData/passed",
                model.path(),
            ],
            0,
        ),
        (
            vec![
                "inspect",
                "--view",
                "effective",
                "--document",
                model.path(),
                "--pointer",
                "/sdfData/passed",
                model.path(),
            ],
            0,
        ),
        (
            vec![
                "inspect",
                "--document",
                missing.path(),
                "--pointer",
                "",
                missing.path(),
            ],
            3,
        ),
        (
            vec![
                "inspect",
                "--view",
                "effective",
                "--document",
                missing.path(),
                "--pointer",
                "",
                missing.path(),
            ],
            3,
        ),
        (
            vec![
                "inspect",
                "--document",
                duplicate.path(),
                "--pointer",
                "",
                duplicate.path(),
            ],
            1,
        ),
        (
            vec![
                "inspect",
                "--view",
                "effective",
                "--document",
                duplicate.path(),
                "--pointer",
                "",
                duplicate.path(),
            ],
            1,
        ),
        (
            vec![
                "inspect",
                "--view",
                "effective",
                "--document",
                broken_ref.path(),
                "--pointer",
                "/sdfData/passed",
                broken_ref.path(),
            ],
            3,
        ),
        (
            vec![
                "sample",
                "--document",
                model.path(),
                "--kind",
                "data",
                "--pointer",
                "/sdfData/passed",
                "--sample",
                sample.path(),
                model.path(),
            ],
            1,
        ),
        (
            vec![
                "sample",
                "--document",
                model.path(),
                "--kind",
                "data",
                "--pointer",
                "/sdfData/passed",
                "--sample",
                admitted.path(),
                model.path(),
            ],
            0,
        ),
        (
            vec![
                "sample",
                "--document",
                model.path(),
                "--kind",
                "data",
                "--pointer",
                "/sdfData/passed",
                "--sample",
                missing.path(),
                model.path(),
            ],
            3,
        ),
    ] {
        let mut plain_args = args.clone();
        plain_args.push("--color=never");
        let expected = run(&plain_args, b"", &[]);
        assert_eq!(expected.status.code(), Some(exit), "{args:?}");
        assert!(expected.stderr.is_empty());
        assert!(!expected.stdout.contains(&0x1b));
        for mode in ["auto", "always", "never"] {
            let color = format!("--color={mode}");
            let mut selected = args.clone();
            selected.push(&color);
            let output = run(&selected, b"", &[("NO_COLOR", "1"), ("TERM", "dumb")]);
            assert_eq!(output.status.code(), expected.status.code());
            assert_presents(&output.stdout, &expected.stdout);
            assert_eq!(output.stdout.contains(&0x1b), mode == "always");
            assert!(output.stderr.is_empty());
            selected.extend(["--format", "json"]);
            let mut plain_json_args = plain_args.clone();
            plain_json_args.extend(["--format", "json"]);
            let json = run(&selected, b"", &[]);
            let expected_json = run(&plain_json_args, b"", &[]);
            assert_eq!(json.stdout, expected_json.stdout);
            assert!(!json.stdout.contains(&0x1b));
        }
    }
    let closed = closed_stdout(&["check", "--color=always", model.path()], b"");
    assert_eq!(closed.status.code(), Some(4));
}

#[cfg(target_os = "linux")]
#[test]
fn automatic_report_styling_uses_actual_stdout_destination() {
    use cli_color_support::terminal;
    let model = InputFile::new(br#"{"info":{},"sdfData":{"passed":{"type":"integer"}}}"#);
    let sample = InputFile::new(b"2");
    for args in [
        vec!["check", model.path()],
        vec![
            "inspect",
            "--document",
            model.path(),
            "--pointer",
            "/sdfData/passed",
            model.path(),
        ],
        vec![
            "inspect",
            "--view",
            "effective",
            "--document",
            model.path(),
            "--pointer",
            "/sdfData/passed",
            model.path(),
        ],
        vec![
            "sample",
            "--document",
            model.path(),
            "--kind",
            "data",
            "--pointer",
            "/sdfData/passed",
            "--sample",
            sample.path(),
            model.path(),
        ],
    ] {
        for (environment, styled) in [
            (vec![], true),
            (vec![("NO_COLOR", "")], true),
            (vec![("NO_COLOR", "1")], false),
            (vec![("TERM", "dumb")], false),
        ] {
            let output = terminal(&args, &environment, false, true);
            assert_eq!(output.status.code(), Some(0));
            assert_eq!(output.stdout.contains(&0x1b), styled);
            assert!(output.stderr.is_empty());
        }
        let redirected = terminal(&args, &[], true, false);
        assert!(!redirected.stdout.contains(&0x1b));
        let mut forced_args = args.clone();
        forced_args.push("--color=always");
        let forced = terminal(&forced_args, &[], true, false);
        assert!(forced.stdout.contains(&0x1b));
    }
}

#[test]
fn generation_and_trace_reports_mark_outcomes_and_separate_counts() {
    let model = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/thermostat-check/thermostat.sdf.json"
    );
    let pointer = "/sdfObject/Thermostat/sdfProperty/targetTemperature";
    let generate = |color: &str| {
        let args = [
            color,
            "generate",
            "--document",
            model,
            "--kind",
            "property",
            "--pointer",
            pointer,
            model,
        ];
        let output = run(&args, b"", &[]);
        assert!(output.status.success(), "{:?}", output.stderr);
        output.stdout
    };
    let styled = generate("--color=always");
    assert_presents(&styled, &generate("--color=never"));
    let styled = String::from_utf8(styled).unwrap();
    assert!(styled.starts_with(
        "\x1b[1;38;2;90;247;142m✔ \x1b[0m\x1b[1;38;2;189;147;249mGenerated values\x1b[0m "
    ));
    assert!(styled.contains(": \x1b[1;38;2;90;247;142mpassed\x1b[0m\n"));
    assert!(styled.contains(concat!(
        "\x1b[38;2;112;120;140mValues:\x1b[0m \x1b[1;38;2;90;247;142m2 admitted\x1b[0m",
        " · \x1b[1;38;2;255;92;87m7 rejected\x1b[0m",
        " · 0 undetermined\n"
    )));
    assert!(styled.contains(&format!(
        "\x1b[1;38;2;90;247;142m✔ \x1b[0m\x1b[1;38;2;189;147;249mproperty {pointer}\x1b[0m: \x1b[1;38;2;90;247;142mcomplete\x1b[0m\n"
    )));

    let trace = format!(
        "{{\"kind\":\"property\",\"pointer\":\"{pointer}\",\"value\":21}}\n\
         {{\"kind\":\"property\",\"pointer\":\"{pointer}\",\"value\":31}}\n"
    );
    let replay = |color: &str| {
        let args = [color, "trace", "--document", model, "--trace", "-", model];
        let output = run(&args, trace.as_bytes(), &[]);
        assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
        output.stdout
    };
    let styled = replay("--color=always");
    assert_presents(&styled, &replay("--color=never"));
    let styled = String::from_utf8(styled).unwrap();
    assert!(styled.contains(": \x1b[1;38;2;255;92;87mfailed\x1b[0m\n"));
    assert!(styled.contains(concat!(
        "\x1b[38;2;112;120;140mEntries:\x1b[0m \x1b[1;38;2;90;247;142m1 passed\x1b[0m",
        " · \x1b[1;38;2;255;92;87m1 failed\x1b[0m",
        " · 0 undetermined\n"
    )));
    assert!(styled.contains(
        "\x1b[38;2;112;120;140mAdmissions:\x1b[0m 1 admitted · 1 rejected · 0 undetermined\n"
    ));
    assert!(styled.contains(&format!(
        "\n\n\x1b[1;38;2;255;92;87m✗ \x1b[0mline 2 property \"{pointer}\": \x1b[1;38;2;255;92;87mfailed\x1b[0m\n"
    )));
    assert!(styled.contains("\n  \x1b[1;38;2;255;92;87m✗ error\x1b[0m sample.bound at "));
}
