# Changelog

## [Unreleased]

## [0.6.2] - 2026-12-21

### Documentation

- Remove the issue prerequisite for substantial changes ([#202](https://github.com/pederbe/esdieff/pull/202))
- Simplify local check and tracker guidance ([#203](https://github.com/pederbe/esdieff/pull/203))
- Remove the blanket two-part code review requirement ([#204](https://github.com/pederbe/esdieff/pull/204))
- Clarify when to record architecture decisions ([#205](https://github.com/pederbe/esdieff/pull/205))
- Use GitHub labels for issue state definitions ([#206](https://github.com/pederbe/esdieff/pull/206))


## [0.6.1] - 2026-12-15

### Dependencies

- Update hotpath, taiki-e/install-action, wrangler ([#189](https://github.com/pederbe/esdieff/pull/189))
- Update rust crate serde-saphyr to v3.1.0 ([#192](https://github.com/pederbe/esdieff/pull/192))


## [0.6.0] - 2026-12-07

### Added

- Check edition-pinned BLE mappings and sdfType names ([#177](https://github.com/pederbe/esdieff/pull/177))
- Check SCIM Device links against supplied models ([#178](https://github.com/pederbe/esdieff/pull/178))

### Fixed

- Clarify SDF draft revisions and model check scope ([#179](https://github.com/pederbe/esdieff/pull/179))

### Dependencies

- Update jsonschema, node, sha2 ([#163](https://github.com/pederbe/esdieff/pull/163))
- Update homebrew/actions, hotpath, jsonschema ([#169](https://github.com/pederbe/esdieff/pull/169))
- Restore compatibility with serde_json updates ([#184](https://github.com/pederbe/esdieff/pull/184))


## [0.5.2] - 2026-11-30

### Dependencies

- Update daily dependencies ([#157](https://github.com/pederbe/esdieff/pull/157))
- Update daily dependencies ([#160](https://github.com/pederbe/esdieff/pull/160))


## [0.5.1] - 2026-11-23

### Dependencies

- Update daily dependencies ([#145](https://github.com/pederbe/esdieff/pull/145))
- Update daily dependencies ([#146](https://github.com/pederbe/esdieff/pull/146))
- Update daily dependencies ([#153](https://github.com/pederbe/esdieff/pull/153))


## [0.5.0] - 2026-11-16

### Changed

- **Breaking:** Remove the redundant --no-color option ([#123](https://github.com/pederbe/esdieff/pull/123))
- **Breaking:** Simplify assessment choices and use bundled registry evidence ([#125](https://github.com/pederbe/esdieff/pull/125))

### Fixed

- Offer only the latest release for installation ([#121](https://github.com/pederbe/esdieff/pull/121))
- Make CLI errors easier to understand and resolve ([#126](https://github.com/pederbe/esdieff/pull/126))
- Explain CLI commands with focused help and examples ([#127](https://github.com/pederbe/esdieff/pull/127))
- Lead sample and trace reports with results and inputs ([#128](https://github.com/pederbe/esdieff/pull/128))
- Make CLI reports and recovery guidance easier to understand ([#130](https://github.com/pederbe/esdieff/pull/130))
- Use the GitHub publisher identifier ([#142](https://github.com/pederbe/esdieff/pull/142))

### Performance

- Speed up repeated pattern checks ([#134](https://github.com/pederbe/esdieff/pull/134))

### Dependencies

- Update daily dependencies ([#119](https://github.com/pederbe/esdieff/pull/119))
- Update daily dependencies ([#141](https://github.com/pederbe/esdieff/pull/141))

### Documentation

- Reorganise the README and the documentation book ([#120](https://github.com/pederbe/esdieff/pull/120))
- Clarify the contributor link to design decisions ([#135](https://github.com/pederbe/esdieff/pull/135))
- Clarify superseded ADR scope and current Context link support ([#136](https://github.com/pederbe/esdieff/pull/136))
- Separate contribution tasks from release operations ([#139](https://github.com/pederbe/esdieff/pull/139))


## [0.4.0] - 2026-11-09

### Added

- Check link values from the Link sdfType draft ([#104](https://github.com/pederbe/esdieff/pull/104))
- Generate link member-rule rejections ([#106](https://github.com/pederbe/esdieff/pull/106))
- Style terminal output with status symbols and a shared palette ([#110](https://github.com/pederbe/esdieff/pull/110))
- Start status lines with their symbol and show field names in grey ([#116](https://github.com/pederbe/esdieff/pull/116))

### Dependencies

- Update rust crate hotpath to v0.31.0 ([#92](https://github.com/pederbe/esdieff/pull/92))
- Update daily dependencies ([#95](https://github.com/pederbe/esdieff/pull/95))

### Documentation

- Give terminal examples the code block background and refresh the landing transcript ([#113](https://github.com/pederbe/esdieff/pull/113))

### Changed

- Generation contract `esdieff.generation/3` replaces `/2` for the Link member
  rule rejections, retaining the report version and trace format. Consumers
  checking the identity must accept the new value.

## [0.3.0] - 2026-11-02

### Development

- Follow rolling stable Rust and install the standard analysis, source, formatting and lint components with the project toolchain.

### Changed

- Classify Property `readable`, `writable` and `observable` changes with
  `--perspective implementer`. Enabling an interaction is breaking and disabling
  it is compatible. Client comparison remains the default with its existing
  classifications. Comparison contract `/9` replaces `/8`, retaining diff
  envelope `1.7` and acknowledgement format `1`. Review intended capability
  differences and regenerate old undetermined acknowledgements where needed.

- Classify grouping-array count changes with `--perspective implementer`.
  Narrowing the permitted counts is breaking, widening is compatible, and
  client comparison remains the default with its existing classifications.
  Comparison contract `/8` replaces `/7`, retaining diff envelope `1.7` and
  acknowledgement format `1`. Review intended differences and regenerate old
  undetermined count acknowledgements where needed.

- Render captured documentation terminal examples with a Rust helper instead of
  Perl. The existing `scripts/ansi-to-html.sh` pipeline and terminal colours stay
  the same, with correctly balanced markup for combined styles and resets.
  Documentation authors need the repository's Rust toolchain to run the helper.

- Replace the door-lock simulator example with a short library example that
  checks the model and eight sample values. Run `cargo run --example lock-demo`
  without a seed argument. The example no longer simulates device behavior.

- Remove `esdieff acquire` and its network transport. Obtain model files with
  your preferred tools, then pass the local files to Esdieff. Acquisition
  receipts are no longer produced. Ordinary local inputs, source metadata and
  model operations keep their existing behavior.

- Replace the JavaScript pattern runtime with the Rust Corvus engine. Pattern
  matching uses fixed internal capacity safeguards and a cooperative backtracking
  timeout. Remove the public `Limits` type and quota-selecting constructors.
  Use `Catalogue::from_inputs`, `Catalogue::take_inputs` and `JsonBuilder::new`,
  and call `DifferenceAcknowledgements::from_json(bytes)` without a limits
  argument. Semantic request options remain unchanged.
  `NumberWork` is now internal. Use `ExactNumber::compare(other)` returning
  `Ordering`, and location `pointer()` accessors without a byte-budget argument.
  Previously unsupported QuickJS capture/name capacities can now complete.
  Report envelopes, condition codes and assessment inventories are unchanged.

- Classify added and removed declarations inside corresponding groupings with
  `--perspective implementer`. Added mandatory obligations are breaking,
  optional additions and established removals are compatible. Incomplete later
  requiredness stays undetermined. Comparison contract `/7` replaces `/6`, with
  diff envelope `1.7` and acknowledgement format `1` unchanged. Review intended
  differences and regenerate old undetermined acknowledgements where needed.

- Classify changes to declaration obligations with `--perspective implementer`.
  Making a corresponding declaration mandatory is breaking, releasing
  obligations alone is compatible, and equivalent resolved requirements produce
  no difference. Declaration presence follows the rules above. Comparison
  contract `/9` includes these rules, with diff envelope `1.7` and acknowledgement
  format `1` unchanged. Review intended differences and regenerate old
  undetermined acknowledgements where classifications have changed.

- Compare revision data changes from an existing device implementation's
  perspective with `diff --perspective implementer`, the library's
  `ComparisonRequest::perspective`, or a saved diff case's `perspective`.
  Client comparison remains the default. Reports state the perspective.
  Other structural implementation obligations remain undetermined and Context
  metadata compatibility remains outside scope. Diff JSON readers must accept
  envelope `1.7` with `policy.perspective` and comparison contract `/9`.
  Whole Action/Event input or output presence changes remain undetermined for
  implementers. Explicit rename mapping remains outside the supported workflow.

### Fixed

- Generate Homebrew recipes that pass current Homebrew style and audit checks.
  Existing installations keep the same release archives and checksums.

- Correct documentation and requirement descriptions for metadata absence,
  implicit defaults, report contracts and current capability boundaries.
  Inspection guidance now distinguishes authored, effective and requirement
  views and uses consistent SDF terminology.
  ([#54](https://github.com/pederbe/esdieff/pull/54),
  [#56](https://github.com/pederbe/esdieff/pull/56))

### Added

- Report Choice admission evidence for generated corpora through borrowed library
  accessors, human output and optional JSON `choice_evidence` detail. Named
  alternatives identify a retained admitted value and its actual sample pointer.
  Skipped alternatives establish no rejection or impossibility. Collection has
  separate limits and cannot displace existing generated values or descriptions.
  Existing generation, admission and Trace contracts remain unchanged.

- Explain generated corpora with admitted examples and boundary candidates,
  rejected outside and other candidates, and undetermined values. The library,
  human report and optional JSON `evidence` fields share these observations.
  Counts describe retained values rather than all constraints or Choice
  alternatives. Report and generation identities and JSON Lines remain unchanged.
- Explore a shared definition with `esdieff reference --uses` or
  `ReferenceRequest::with_uses()`. The Markdown reference lists effective
  consumers across supplied models, inherited and overridden scalar values,
  and links to current, previous and importing sources. Use navigation accepts
  named definitions including `sdfData`. Ordinary selection and report formats
  are unchanged.
- Export selected effective payload constraints as JSON Schema Draft 2020-12
  through `esdieff schema` and `Catalogue::export_schema`. The separate
  `esdieff.schema/1` report states fidelity and withholds schemas containing
  unsupported meaning. Existing commands and report formats are unchanged.
- Generate pattern-aware string representatives for a documented ASCII subset,
  combining length limits and required map entries. Revision comparison can use
  them as breaking witnesses. Generation now reports `esdieff.generation/2` and
  comparison `esdieff.revision-comparison/4`. Consumers checking those identities
  must accept the new values. Report schemas and recorded traces are unchanged.
- Generate a Markdown model reference for a selected Thing or Object with
  effective constraints, illustrative admitted values and source origins. Use
  `esdieff reference --document MODEL --pointer POINTER INPUT...` or the
  library’s `ReferenceRequest`. Existing commands and report formats are unchanged.

### Documentation and maintenance

- Add a guide to resolving missing and ambiguous name references, including
  namespace lookup and supplied-document examples. Connect shared-definition
  exploration to revision comparison in the authoring workflow.
  ([#52](https://github.com/pederbe/esdieff/pull/52),
  [#53](https://github.com/pederbe/esdieff/pull/53))
- Finalize source changelogs before weekly release preparation and record
  published release notes through pull requests. Keep source entries separate
  from published notes, and check the recorded notes against their release.
  These changes maintain release records without changing model operations.
  ([#37](https://github.com/pederbe/esdieff/pull/37),
  [#38](https://github.com/pederbe/esdieff/pull/38),
  [#39](https://github.com/pederbe/esdieff/pull/39),
  [#40](https://github.com/pederbe/esdieff/pull/40))
- Update optional Hotpath profiling from `0.30.0` to `0.30.3`, website tooling
  Wrangler from `4.154.0` to `4.156.0`, Node.js from `26.12.1` to `26.13.0`
  and the Homebrew setup action revision.
  ([#41](https://github.com/pederbe/esdieff/pull/41),
  [#66](https://github.com/pederbe/esdieff/pull/66))
- Move checks that depend on internal resource controls into the internal test
  suite, retaining public library and command-line coverage for the fixed
  resource API. Separate pattern semantics checks from the default deadline.
  ([#40](https://github.com/pederbe/esdieff/pull/40),
  [#73](https://github.com/pederbe/esdieff/pull/73))

[Full comparison](https://github.com/pederbe/esdieff/compare/v0.2.0...v0.3.0)

## [0.2.0] - 2026-10-30

### Added

- Check and inspect Context metadata, such as serial numbers and installation
  locations, under Objects and Things. Support follows nonaffordance draft 06
  alongside RFC 9880. See the [Context guide](docs/context-contract.md) for the
  supported draft semantics and limitations. ([#28](https://github.com/pederbe/esdieff/pull/28))
- Reuse and refine Context definitions through local and supplied-document
  references, including inherited metadata, additions and deletions.
  ([#29](https://github.com/pederbe/esdieff/pull/29))
- Author Things from Objects containing Context metadata, refine their Context
  descriptions and edit supported qualities on authored Context definitions.
  ([#30](https://github.com/pederbe/esdieff/pull/30))
- Check supplied Context values with `sample --kind context` or a Check plan,
  using their effective inherited and refined constraints.
  ([#31](https://github.com/pederbe/esdieff/pull/31))
- Generate deterministic test values for selected Context metadata and replay
  Context vectors against the same or a changed model.
  ([#32](https://github.com/pederbe/esdieff/pull/32))
- Show added, removed and changed Context definitions in revision comparisons.
  Compatibility assesses client interactions only. A compatible result does not
  establish compatibility for consumers of Context metadata.
  ([#33](https://github.com/pederbe/esdieff/pull/33))

### Changed

- Diff JSON reports use version `1.6` instead of `1.5`, and the comparison
  contract is `esdieff.revision-comparison/3` instead of `/2`. Report consumers
  that require the earlier identities must be updated, including for comparisons
  without Context. Reports now state the client-interaction compatibility scope.
  ([#33](https://github.com/pederbe/esdieff/pull/33))
- Reuse one pattern engine per trace or generation request. The measured
  pattern-heavy workloads check recorded traces about 6 times faster and generate
  test values about twice as fast. Rarely, a value with no pattern polls to spare
  is now undetermined in a trace or generation request where it would settle on
  its own. ([#20](https://github.com/pederbe/esdieff/pull/20))

### Fixed

- Explain why a recorded trace value is undetermined, including incomplete
  checking alongside model errors.
  ([#27](https://github.com/pederbe/esdieff/pull/27))

### Installation and documentation

- Install on Linux with one command that configures the signed package source
  and installs the package. ([#17](https://github.com/pederbe/esdieff/pull/17))
- Lead Windows installation with the available release ZIP and automate WinGet
  catalogue submissions. External catalogue admission remains separate.
  ([#15](https://github.com/pederbe/esdieff/pull/15),
  [#16](https://github.com/pederbe/esdieff/pull/16))
- Add a workflow guide with an interactive process map, plus all five Context
  draft examples and an example revision comparison.
  ([#26](https://github.com/pederbe/esdieff/pull/26),
  [#34](https://github.com/pederbe/esdieff/pull/34))

## [0.1.0] - 2026-10-27

The first public release of Esdieff provides a Rust library and command-line
tool for working with connected-device models in Semantic Definition Format.

- Inspect and check supplied models, shared definitions and references.
- Compare model revisions and review changes that affect applications.
- Generate test values and check samples and recorded values against models.
- Author and edit composed models while retaining source information.
- Save human, JSON, SARIF and Markdown reports for supported operations.
- Acquire an explicitly selected GitHub document with a pinned revision and digest.
