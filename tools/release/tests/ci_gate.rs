#![cfg(target_os = "linux")]

use std::{fs, path::Path, process::Command};

#[test]
fn post_merge_selection_tracks_website_and_cache_inputs_independently() {
    let workflow = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"),
    )
    .unwrap();
    let selection = workflow
        .split_once("\n  checks:\n")
        .unwrap()
        .0
        .rsplit_once("        run: |\n")
        .unwrap()
        .1
        .lines()
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    // Supply changed paths independently of the working tree under test.
    let script = format!(
        "git() {{ if [ \"$1\" = cat-file ]; then return 0; fi; printf '%s\\0' \"$CHANGED_PATH\"; if [ -n \"${{SECOND_CHANGED_PATH:-}}\" ]; then printf '%s\\0' \"$SECOND_CHANGED_PATH\"; fi; }}\n{selection}"
    );
    let temporary = std::env::temp_dir().join(format!(
        "esdieff-ci-selection-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&temporary).unwrap();
    let output_path = temporary.join("outputs");
    let plan = |event: &str, base: &str, path: &str, second: &str| {
        fs::write(&output_path, "").unwrap();
        let output = Command::new("bash")
            .args(["-c", &script])
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .env("EVENT", event)
            .env("BASE", base)
            .env("CHANGED_PATH", path)
            .env("SECOND_CHANGED_PATH", second)
            .env("RUNNER_TEMP", &temporary)
            .env("GITHUB_OUTPUT", &output_path)
            .output()
            .unwrap();
        assert!(output.status.success(), "path selection failed for {path}");
        let output = fs::read_to_string(&output_path).unwrap();
        let (checks, warm) = output.split_once("warm=").expect("cache decision");
        (checks.to_owned(), warm.trim().parse::<bool>().unwrap())
    };
    let selected =
        |event: &str, base: &str, path: &str, second: &str| plan(event, base, path, second).0;
    for path in [
        "Cargo.lock",
        "Cargo.toml",
        "tools/release/Cargo.lock",
        "tools/release/Cargo.toml",
        "tools/terminal-html/Cargo.lock",
        "tools/terminal-html/Cargo.toml",
        "rust-toolchain.toml",
        ".cargo/config.toml",
        ".github/actions/cargo-download-cache/action.yml",
        ".github/actions/tool/action.yml",
        ".github/workflows/ci.yml",
        "scripts/check.sh",
        "scripts/check-plan.sh",
        "scripts/install-dist.sh",
    ] {
        assert!(plan("push", "base", path, "").1, "{path}");
    }
    for path in [
        "src/lib.rs",
        "tools/release/src/smoke.rs",
        "tools/terminal-html/src/main.rs",
        "docs/source-workflow.md",
        "tools/site/package-lock.json",
        ".github/actions/site-dependencies/action.yml",
        ".github/workflows/website.yml",
        "renovate.json",
    ] {
        assert!(!plan("push", "base", path, "").1, "{path}");
    }
    for (first, second) in [
        ("Cargo.lock", "site/index.html"),
        ("site/index.html", "Cargo.lock"),
    ] {
        let (checks, warm) = plan("push", "base", first, second);
        assert!(warm && checks.contains("website=true"));
    }
    assert!(plan("push", "", "README.md", "").1);
    assert!(workflow.contains("warm: ${{ steps.paths.outputs.warm }}"));
    let warm_job = workflow
        .split_once("\n  warm:\n")
        .unwrap()
        .1
        .split_once("\n  docs:\n")
        .unwrap()
        .0;
    for required in [
        "github.repository == 'pederbe/esdieff'",
        "github.event_name == 'push'",
        "github.ref == 'refs/heads/main'",
        "needs.changes.outputs.warm == 'true'",
        "bash scripts/check.sh --warm",
    ] {
        assert!(warm_job.contains(required), "missing {required}");
    }
    for (path, rust, docs, website) in [
        ("site/index.html", false, true, true),
        ("site/og.png", false, true, true),
        ("tools/site/package-lock.json", false, true, true),
        (
            ".github/actions/site-dependencies/action.yml",
            false,
            true,
            true,
        ),
        ("docs/source-workflow.md", false, true, true),
        ("docs/guides/testing-values.md", false, true, true),
        ("book.toml", false, true, true),
        ("CONTEXT.md", false, true, true),
        ("GLOSSARY.md", false, true, true),
        ("wrangler.jsonc", false, true, true),
        ("scripts/build-site.sh", false, true, true),
        (".github/workflows/website.yml", false, true, true),
        ("README.md", false, true, false),
        ("src/lib.rs", true, false, false),
        (".github/FUNDING.yml", false, false, false),
        (".github/workflows/release-plz.yml", false, false, false),
    ] {
        assert_eq!(
            selected("pull_request", "checked-base", path, ""),
            format!(
                "rust={rust}\nrelease_tools=false\nartifacts=false\ndocs={docs}\nwebsite={website}\n"
            ),
            "incorrect check and deployment selection for {path}"
        );
        assert_eq!(
            selected("push", "checked-base", path, ""),
            format!(
                "rust=false\nrelease_tools=false\nartifacts=false\ndocs=false\nwebsite={website}\n"
            ),
            "incorrect post-merge website selection for {path}"
        );
    }
    for base in ["checked-base", ""] {
        assert_eq!(
            selected("workflow_dispatch", base, "src/lib.rs", ""),
            "rust=true\nrelease_tools=true\nartifacts=true\ndocs=true\nwebsite=true\n",
            "manual CI and the manually dispatched release caller must retain full checks"
        );
    }
    for (path, artifacts) in [
        ("tools/release/tests/ci_gate.rs", false),
        ("release-plz.toml", false),
        ("tools/release/changelog.sh", false),
        ("tools/release/tests/fixtures/gh.rs", false),
        ("tools/release/src/distribution_checks.rs", false),
        ("tools/release/src/metadata.rs", false),
        ("tools/release/src/distribution.rs", true),
        ("tools/release/src/smoke.rs", true),
        ("tools/release/src/licenses.rs", true),
        ("tools/release/Cargo.toml", true),
        ("tools/release/Cargo.lock", true),
        (".github/workflows/artifacts.yml", true),
        (".github/workflows/release.yml", true),
        (".github/workflows/distribution.yml", true),
        (".github/workflows/package-repository.yml", true),
    ] {
        assert_eq!(
            selected("pull_request", "checked-base", path, ""),
            format!(
                "rust=false\nrelease_tools=true\nartifacts={artifacts}\ndocs=false\nwebsite=false\n"
            ),
            "incorrect release-helper coverage for {path}"
        );
        assert_eq!(
            selected("push", "checked-base", path, ""),
            "rust=false\nrelease_tools=false\nartifacts=false\ndocs=false\nwebsite=false\n",
            "post-merge selection must not repeat release-helper checks: {path}"
        );
    }
    for path in [
        "src/lib.rs",
        "examples/thermostat-check/rich.sdf.json",
        "tests/fixtures/model.json",
        "scripts/check.sh",
        ".github/workflows/stable-clippy.yml",
        "unknown-input",
    ] {
        for helper in ["", "tools/release/tests/ci_gate.rs"] {
            assert_eq!(
                selected("pull_request", "checked-base", path, helper),
                format!(
                    "rust=true\nrelease_tools={}\nartifacts=false\ndocs=false\nwebsite=false\n",
                    !helper.is_empty()
                ),
                "application, shared or unknown inputs must retain full checks: {path}"
            );
        }
    }
    // Application changes are checked on every platform. Release installation checks
    // also run when what a release packages or what its builds depend on changes.
    for path in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "dist-workspace.toml",
        "about.toml",
        "about.hbs",
        "packaging/homebrew/esdieff.rb",
        "scripts/check-packages.sh",
        "scripts/install-dist.sh",
        ".github/actions/cargo-download-cache/action.yml",
    ] {
        assert_eq!(
            selected("pull_request", "checked-base", path, ""),
            "rust=true\nrelease_tools=false\nartifacts=true\ndocs=false\nwebsite=false\n",
            "packaged inputs must retain release installation checks: {path}"
        );
        assert_eq!(
            selected("push", "checked-base", path, ""),
            "rust=false\nrelease_tools=false\nartifacts=false\ndocs=false\nwebsite=false\n",
            "post-merge selection must not repeat packaged-input checks: {path}"
        );
    }
    assert_eq!(
        selected(
            "pull_request",
            "checked-base",
            ".github/workflows/ci.yml",
            ""
        ),
        "rust=true\nrelease_tools=false\nartifacts=true\ndocs=true\nwebsite=false\n",
        "CI workflow edits must exercise the checks it defines"
    );
    assert_eq!(
        selected("push", "checked-base", ".github/workflows/ci.yml", ""),
        "rust=false\nrelease_tools=false\nartifacts=false\ndocs=false\nwebsite=false\n",
        "CI workflow edits must not repeat checks or deploy after merge"
    );
    // Shared actions install tools for the release, documentation and website jobs.
    assert_eq!(
        selected(
            "pull_request",
            "checked-base",
            ".github/actions/tool/action.yml",
            ""
        ),
        "rust=false\nrelease_tools=false\nartifacts=true\ndocs=true\nwebsite=true\n",
        "shared actions must retain the checks of every job that uses them"
    );
    assert_eq!(
        selected("workflow_call", "", "tools/release/tests/ci_gate.rs", ""),
        "rust=true\nrelease_tools=true\nartifacts=true\ndocs=true\nwebsite=true\n",
        "release validation without a comparison base must retain full checks"
    );
    fs::remove_dir_all(temporary).unwrap();
}

#[test]
fn aggregate_requires_selected_checks_and_accepts_only_intentional_skips() {
    let workflow = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"),
    )
    .unwrap();
    let gate = workflow
        .rsplit_once("        run: |\n")
        .unwrap()
        .1
        .lines()
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    for (changes, checks, docs, artifacts, rust_selected, docs_selected, expected) in [
        (
            "success", "skipped", "skipped", "skipped", "", "false", false,
        ),
        (
            "success", "skipped", "skipped", "skipped", "false", "invalid", false,
        ),
        (
            "success", "success", "success", "skipped", "true", "true", true,
        ),
        (
            "success", "skipped", "success", "skipped", "false", "true", true,
        ),
        (
            "success", "skipped", "skipped", "skipped", "false", "false", true,
        ),
        (
            "failure", "skipped", "skipped", "skipped", "false", "false", false,
        ),
        (
            "cancelled",
            "skipped",
            "skipped",
            "skipped",
            "false",
            "false",
            false,
        ),
        (
            "success", "failure", "success", "skipped", "true", "true", false,
        ),
        (
            "success",
            "cancelled",
            "success",
            "skipped",
            "true",
            "true",
            false,
        ),
        // Release checks that ran without being selected are not an intentional skip.
        (
            "success", "success", "success", "success", "true", "true", false,
        ),
        (
            "success", "success", "skipped", "skipped", "true", "true", false,
        ),
        (
            "success", "skipped", "failure", "skipped", "false", "true", false,
        ),
    ] {
        let mut command = Command::new("bash");
        command
            .args(["-c", &gate])
            .env("CHANGES_RESULT", changes)
            .env("WEBSITE_SELECTED", "false")
            .env("CHECKS_RESULT", checks)
            .env("DOCS_RESULT", docs)
            .env("ARTIFACTS_RESULT", artifacts)
            .env("RUST_SELECTED", rust_selected)
            .env("RELEASE_TOOLS_SELECTED", "false")
            .env("ARTIFACTS_SELECTED", "false")
            .env("DOCS_SELECTED", docs_selected);
        for warm in ["true", "false", "", "invalid"] {
            let output = command.env("WARM_SELECTED", warm).output().unwrap();
            assert_eq!(
                output.status.success(),
                expected && matches!(warm, "true" | "false"),
                "incorrect aggregate result for checks={checks}, docs={docs}, artifacts={artifacts}, warm={warm}"
            );
        }
    }
    for (artifacts_selected, artifacts_result) in [("false", "skipped"), ("true", "success")] {
        for checks_result in ["success", "failure", "cancelled", "skipped"] {
            for actual_artifacts in ["success", "skipped", "failure", "cancelled"] {
                let output = Command::new("bash")
                    .args(["-c", &gate])
                    .env("CHANGES_RESULT", "success")
                    .env("WEBSITE_SELECTED", "false")
                    .env("WARM_SELECTED", "false")
                    .env("CHECKS_RESULT", checks_result)
                    .env("DOCS_RESULT", "skipped")
                    .env("ARTIFACTS_RESULT", actual_artifacts)
                    .env("RUST_SELECTED", "false")
                    .env("RELEASE_TOOLS_SELECTED", "true")
                    .env("ARTIFACTS_SELECTED", artifacts_selected)
                    .env("DOCS_SELECTED", "false")
                    .output()
                    .unwrap();
                assert_eq!(
                    output.status.success(),
                    checks_result == "success" && actual_artifacts == artifacts_result,
                    "incorrect helper gate for checks={checks_result}, artifacts={artifacts_selected}/{actual_artifacts}"
                );
            }
        }
    }
}

#[test]
fn local_checks_follow_the_plan() {
    let run = |tracked: &str, untracked: &str, args: &[&str]| {
        let output = Command::new("bash")
            .args([
                "-c",
                r#"
                git() {
                    case $1 in
                        merge-base) if [[ $TRACKED == missing ]]; then return 1; fi; echo base ;;
                        cat-file) return 0 ;;
                        diff) if [[ -n $TRACKED ]]; then printf '%s\0' "$TRACKED"; fi ;;
                        ls-files) if [[ -n $NEW ]]; then printf '%s\0' "$NEW"; fi ;;
                        *) exit 98 ;;
                    esac
                }
                cargo() { echo "cargo $*"; }
                rustc() { echo "rustc $*"; }
                bash() { echo "bash $*"; }
                source scripts/check.sh
            "#,
                "scripts/check.sh",
            ])
            .args(args)
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .env("TRACKED", tracked)
            .env("NEW", untracked)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    for (tracked, new, cargo, site) in [
        ("", "", 0, false),
        ("src/lib.rs", "", 9, false),
        ("tools/release/tests/ci_gate.rs", "", 3, false),
        ("README.md", "", 2, true),
        ("", "site/index.html", 2, true),
        ("tools/release/tests/ci_gate.rs", "docs/new.md", 5, true),
        ("src/lib.rs", "docs/new.md", 9, true),
        ("missing", "", 9, true),
    ] {
        let calls = run(tracked, new, &[]);
        assert_eq!(calls.matches("cargo ").count(), cargo, "{calls}");
        assert_eq!(
            calls.matches("bash scripts/build-site.sh").count(),
            usize::from(site),
            "{calls}"
        );
        if site && cargo < 9 {
            assert!(calls.contains("cargo test --locked --doc"));
            assert!(calls.contains("tools/terminal-html/Cargo.toml --locked --test user_docs"));
        }
    }
    let preview = run("src/lib.rs", "docs/new.md", &["--plan"]);
    assert!(preview.contains("rust=true") && preview.contains("docs=true"));
    assert!(preview.contains("warm=false"));
    assert!(run("", "tools/terminal-html/Cargo.lock", &["--plan"]).contains("warm=true"));
    assert!(!preview.contains("cargo ") && !preview.contains("bash "));
}

#[test]
fn maintained_check_command_limits_only_the_requested_scope() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (argument, count) in [
        ("--all", 9),
        ("--release-tools-only", 3),
        ("--warm", 6),
        ("--clippy", 3),
        ("--doctests", 1),
    ] {
        let output = Command::new("bash")
            .args([
                "-c",
                "cargo() { printf '%s\\n' \"$*\"; }; export -f cargo; bash scripts/check.sh $1",
                "checks",
                argument,
            ])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let commands = String::from_utf8(output.stdout).unwrap();
        assert_eq!(commands.lines().count(), count);
        if argument == "--clippy" {
            for manifest in [
                "Cargo.toml",
                "tools/release/Cargo.toml",
                "tools/terminal-html/Cargo.toml",
            ] {
                assert!(commands.lines().any(|line| line
                    == format!(
                        "clippy --manifest-path {manifest} --locked --all-targets -- -D warnings"
                    )));
            }
        }
        if argument == "--doctests" {
            assert_eq!(commands.trim(), "test --locked --doc");
            let workflow = include_str!("../../../.github/workflows/ci.yml");
            let docs = workflow
                .split_once("\n  docs:\n")
                .unwrap()
                .1
                .split_once("\n  artifacts:\n")
                .unwrap()
                .0;
            assert!(docs.contains("if: needs.changes.outputs.rust == 'false'\n        run: bash scripts/check.sh --doctests"));
        }
        if argument == "--release-tools-only" {
            assert!(
                commands
                    .lines()
                    .all(|line| line.contains("--manifest-path tools/release/Cargo.toml"))
            );
        }
    }
    let output = Command::new("bash")
        .args(["scripts/check.sh", "--unknown"])
        .current_dir(root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn scheduled_clippy_only_runs_when_stable_changes() {
    let workflow = include_str!("../../../.github/workflows/stable-clippy.yml");
    let (probe, clippy) = workflow.split_once("\n  clippy:\n").unwrap();
    assert!(probe.contains("schedule:"));
    assert!(probe.contains("Observed Rust ${{ steps.detect.outputs.version }}"));
    assert!(clippy.contains("if: needs.stable.outputs.changed == 'true'"));
    assert!(clippy.contains("RUSTUP_TOOLCHAIN: ${{ needs.stable.outputs.version }}"));
    assert!(clippy.contains("run: bash scripts/check.sh --clippy"));
    let matrix = "os: [ubuntu-22.04, ubuntu-22.04-arm, macos-26, windows-2022]";
    assert!(clippy.contains(matrix));
    assert!(include_str!("../../../.github/workflows/ci.yml").contains(matrix));

    // Stub the release feed and the filtered GitHub API responses. The latest
    // run had no observation, so look back to the preceding successful probe.
    let detect = probe
        .split_once("        run: |\n")
        .unwrap()
        .1
        .split_once("\n      - name:")
        .unwrap()
        .0;
    let script = format!(
        r#"
        curl() {{ printf '[pkg.rust]\nversion = "9.9.9 (ignored)"\n[pkg.rustc]\nversion = "%s (hash date)"\n' "$CURRENT"; }}
        gh() {{
            case "$2" in
                */workflows/stable-clippy.yml/runs\?branch=main\&status=completed*)
                    if [[ $PREVIOUS != none ]]; then printf '3\n2\n1\n'; fi ;;
                */runs/3/jobs) ;;
                */runs/2/jobs) if [[ $PREVIOUS == unavailable ]]; then return 1; fi; echo "$PREVIOUS" ;;
                *) exit 98 ;;
            esac
        }}
        {detect}
        "#
    );
    for (previous, current, expected) in [
        ("none", "1.101.0", Some(false)),
        ("none", "1.101.1", Some(true)),
        ("1.101.0", "1.101.1", Some(true)),
        ("1.101.1", "1.101.1", Some(false)),
        ("1.101.1", "1.102.0", Some(true)),
        ("1.101.1", "nightly", None),
        ("invalid", "1.101.1", None),
        ("unavailable", "1.101.1", None),
    ] {
        let output = Command::new("bash")
            .args(["-c", &script])
            .env("CURRENT", current)
            .env("PREVIOUS", previous)
            .env("GITHUB_REPOSITORY", "pederbe/esdieff")
            .env("GITHUB_OUTPUT", "/dev/stdout")
            .output()
            .unwrap();
        assert_eq!(output.status.success(), expected.is_some(), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        match expected {
            Some(changed) => assert!(
                stdout.ends_with(&format!("version={current}\nchanged={changed}\n")),
                "{stdout}"
            ),
            None => assert!(!stdout.contains("changed=")),
        }
    }
}

#[test]
fn scheduled_clippy_reports_once_per_version() {
    let workflow = include_str!("../../../.github/workflows/stable-clippy.yml");
    let (checks, report) = workflow.split_once("\n  report:\n").unwrap();
    assert!(checks.contains("group: stable-clippy"));
    assert!(!checks.contains("issues: write"));
    assert!(report.contains("needs: [stable, clippy]"));
    assert!(report.contains("!cancelled() && github.event_name == 'schedule'"));
    assert!(report.contains("needs.clippy.result == 'failure'"));
    assert!(report.contains("issues: write"));
    assert!(!report.contains("actions/checkout"));

    let script = report
        .split_once("        run: |\n")
        .unwrap()
        .1
        .lines()
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    // Intercept the API calls and return the filtered responses from gh.
    let stub = r#"
        gh() {
            case "$2" in
                */issues\?state=all\&creator=github-actions%5Bbot%5D\&per_page=100)
                    [[ $3 == --paginate && $5 == *'<!-- esdieff-stable-clippy:1.101.1 -->'* ]] || return 90
                    case $CASE in
                        lookup-error) return 1 ;;
                        open|closed) printf '42\t%s\ttrue\n' "$CASE" ;;
                        unassigned) printf '42\topen\tfalse\n' ;;
                    esac ;;
                */actions/runs/99/jobs)
                    echo '- [Linux](link-a)'
                    echo '- [Windows](link-b)' ;;
                */issues)
                    printf 'CREATE %s\n' "$*" >&2
                    printf '42\topen\ttrue\n' ;;
                */issues/42/assignees)
                    printf 'ASSIGN %s\n' "$*" >&2
                    echo true ;;
                *) return 91 ;;
            esac
        }
    "#;
    for case in ["new", "open", "closed", "unassigned", "lookup-error"] {
        let output = Command::new("bash")
            .args(["-c", &format!("{stub}\n{script}")])
            .env("CASE", case)
            .env("VERSION", "1.101.1")
            .env("GITHUB_REPOSITORY", "example/project")
            .env("GITHUB_SERVER_URL", "https://github.com")
            .env("GITHUB_RUN_ID", "99")
            .env("GITHUB_SHA", "1234567890")
            .env("GITHUB_STEP_SUMMARY", "/dev/stdout")
            .output()
            .unwrap();
        assert_eq!(
            output.status.success(),
            case != "lookup-error",
            "{case}: {output:?}"
        );
        let writes = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            writes.matches("CREATE ").count(),
            usize::from(case == "new")
        );
        assert_eq!(
            writes.matches("ASSIGN ").count(),
            usize::from(case == "unassigned")
        );
        if matches!(case, "new" | "unassigned") {
            assert!(writes.contains("assignees[]=pederbe"));
        }
        if case == "new" {
            for detail in [
                "## Problem",
                "## Desired outcome",
                "## Evidence",
                "RUSTUP_TOOLCHAIN=1.101.1 bash scripts/check.sh --clippy",
                "example/project/actions/runs/99",
                "[Linux](link-a)",
                "[Windows](link-b)",
                "<!-- esdieff-stable-clippy:1.101.1 -->",
            ] {
                assert!(writes.contains(detail), "{detail}");
            }
        }
    }
}
