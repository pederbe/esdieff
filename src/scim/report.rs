//! Shared counts, source identities and bounded entry detail in both presentations.
use super::{SCIM_CONTRACT, ScimEntry, ScimResult};
use crate::HumanStyle;
use crate::human::{HumanText, Role};
use crate::report::{WireBasis, selected};
use serde_json::{Value, json};

const DRAFT_13: &str =
    "https://www.ietf.org/archive/id/draft-ietf-asdf-sdf-protocol-mapping-13.html#section-5";

impl ScimResult<'_> {
    pub fn to_json(&self) -> String {
        let device = &self.device;
        let row = json!({
            "id": device.id.get(), "key": device.key, "role": "device",
            "acquisition": device.acquisition, "decode": device.decode,
            "content_complete": device.content_complete, "retained_bytes": device.bytes,
        });
        let (sources, mut presentation) = selected::sources(self.catalogue, [(row, None)]);
        if self.omitted > 0 {
            presentation.push(json!({
                "field": "result.entries", "reason": "report_limit", "omitted_count": self.omitted
            }));
        }
        let total = self.device_checks + self.counts.total;
        let interpretations = if self.relocation {
            &["copied-reference-relocation/1"][..]
        } else {
            &[]
        };
        let base = json!({
            "schema": "esdieff.report", "version": "1.5", "operation": "scim",
            "request": {
                "assessment": null, "inventory": null,
                "scim": {"contract": SCIM_CONTRACT, "edition": self.edition.as_str(), "device": device.id.get()},
                "scope": {"kind": "scim_association"}
            },
            "sources": sources,
            "baseline": {"id": "rfc9880/base-1", "rfc": "9880", "interpretations": interpretations,
                "corrections": [], "deviations": [], "registry_knowledge": [],
                "extensions": [{"id": "draft-ietf-asdf-sdf-protocol-mapping-13",
                    "citation": DRAFT_13,
                    "sha256": "8b6e883ff519ea32fe1b3c47e524515ff448abdafe7799114ae91d3e07457467",
                    "scope": "SCIM Device associations",
                    "limitations": ["supplied models", "Thing and Object coordinates"]}]},
            "policy": {"restrictions": ["A002"], "strict_warnings": false},
            "outcome": {"complete": self.complete(), "errors": self.errors, "warnings": 0, "notices": 0,
                "incomplete_checks": self.incomplete_checks, "strict_warnings": false,
                "disposition": self.disposition().as_str()},
            "coverage": {"requested": {"inventory": null, "count_unit": "scim_check",
                    "total": total, "assessed": total - self.incomplete_checks, "not_applicable": 0,
                    "unassessed": 0, "undetermined": self.incomplete_checks},
                "broader": {"inventory": null, "state": "partial", "inventory_status": "unavailable"},
                "rows": [], "rows_omitted": 0, "omissions": []},
            "diagnostics": {"retained": 0, "omitted": 0, "truncated": !presentation.is_empty(),
                "reasons": selected::reasons(&presentation), "omissions": presentation, "items": []},
            "result": {"kind": "scim", "links": {"total": self.counts.total,
                "matched": self.counts.matched, "invalid": self.counts.invalid,
                "undetermined": self.counts.undetermined}, "entries_omitted": self.omitted}
        });
        let mut details = String::new();
        for entry in &self.entries {
            if !details.is_empty() {
                details.push(',');
            }
            details.push_str(&entry_json(entry, device.id.get()).to_string());
        }
        selected::splice(base, "entries", &details)
    }

    pub fn to_human(&self) -> String {
        self.to_human_with_style(HumanStyle::Plain)
    }

    pub fn to_human_with_style(&self, style: HumanStyle) -> String {
        let mut text = HumanText::new(style);
        text.heading("SCIM Device model references");
        text.push(' ');
        let disposition = self.disposition();
        text.status(Role::disposition(disposition), disposition.as_str());
        text.push_str(&format!(
            "\nRules: {} ({})\nReferences: {} total, {} matched, {} invalid, {} undetermined\n{} errors, {} incomplete checks\n",
            self.edition.document_revision(), self.edition.as_str(),
            self.counts.total, self.counts.matched, self.counts.invalid, self.counts.undetermined,
            self.errors, self.incomplete_checks,
        ));
        for entry in &self.entries {
            human_entry(&mut text, entry, self);
        }
        if self.omitted != 0 {
            text.push_str(&format!(
                "{} more entries omitted for the report size\n",
                self.omitted
            ));
        }
        text.finish(self.catalogue.limits.report_bytes)
    }
}

pub(super) fn entry_bytes(entry: &ScimEntry, result: &ScimResult<'_>) -> usize {
    let json = entry_json(entry, result.device.id.get()).to_string().len() + 1;
    let mut human = HumanText::new(HumanStyle::Ansi);
    human_entry(&mut human, entry, result);
    json.max(human.len())
}

fn entry_json(entry: &ScimEntry, device: u32) -> Value {
    let target = entry.target().map(|target| {
        json!({"kind": "effective", "root": target.root().get(), "pointer": target.pointer()})
    });
    let competing = entry.competing().map(
        |(roots, pointer)| json!({"roots": roots.map(crate::SourceId::get), "pointer": pointer}),
    );
    let basis = if entry.code.starts_with("scim.") {
        WireBasis {
            kind: "interpretation",
            id: Some("draft-ietf-asdf-sdf-protocol-mapping-13"),
            citation: Some(DRAFT_13),
        }
    } else {
        WireBasis::decoding(entry.code)
    };
    json!({
        "index": entry.index, "status": entry.status.as_str(), "message": entry.message,
        "code": entry.code, "basis": basis.to_json(),
        "location": {"kind": "device", "source_id": device, "pointer": entry.pointer,
            "span": entry.span.as_ref().map(|span| [span.start, span.end])},
        "target": target, "competing": competing,
        "unavailable_source": entry.unavailable_source().map(crate::SourceId::get),
    })
}

fn human_entry(text: &mut HumanText, entry: &ScimEntry, result: &ScimResult<'_>) {
    text.status(
        Role::disposition(entry.status.disposition()),
        entry.status.as_str(),
    );
    text.push_str(&format!(" at Device {}", json!(entry.pointer)));
    if let Some(span) = &entry.span {
        text.push_str(&format!(" bytes {}..{}", span.start, span.end));
    }
    text.push_str(&format!(": {}\n", entry.message));
    if let Some(target) = entry.target() {
        model_line(text, result, "Model", target.root(), Some(target.pointer()));
    }
    if let Some((roots, pointer)) = entry.competing() {
        for root in roots {
            model_line(text, result, "Competing model", root, Some(pointer));
        }
    }
    if let Some(source) = entry.unavailable_source() {
        model_line(
            text,
            result,
            "Unavailable model evidence in source",
            source,
            None,
        );
    }
}

fn model_line(
    text: &mut HumanText,
    result: &ScimResult<'_>,
    prefix: &str,
    id: crate::SourceId,
    pointer: Option<&str>,
) {
    let source = result.catalogue.source(id).expect("model evidence source");
    let label = source.label().unwrap_or(source.key());
    text.push_str(&format!("  {prefix} {} {}", id.get(), json!(label)));
    if let Some(pointer) = pointer {
        text.push_str(&format!(" at {}", json!(pointer)));
    }
    text.push('\n');
}
