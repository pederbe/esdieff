//! Offline SCIM Device model references from SDF Protocol Mapping, revision 13, Section 5.
mod report;

use crate::effective::{GlobalCoordinate, ScimResolver};
use crate::json::{Budget, parse_value, validate_pointer};
use crate::uri::{decode_fragment, valid_relative_reference, valid_uri};
use crate::{Catalogue, Class, Disposition, JsonKind, JsonView, Source, SourceId};
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::ops::Range;
use std::path::Path;
use std::str::FromStr;

const DEVICE: &str = "urn:ietf:params:scim:schemas:core:2.0:Device";
const EXTENSION: &str = "urn:ietf:params:scim:schemas:extension:sdf:2.0:Device";

pub const SCIM_CONTRACT: &str = "esdieff.scim/1";

/// The edition of the SCIM SDF extension to check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ScimEdition {
    Draft13,
}

impl ScimEdition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft13 => "draft-13",
        }
    }

    fn document_revision(self) -> &'static str {
        match self {
            Self::Draft13 => "SDF Protocol Mapping, revision 13",
        }
    }
}

impl FromStr for ScimEdition {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "draft-13" => Ok(Self::Draft13),
            _ => Err("supported SCIM SDF extension edition is draft-13"),
        }
    }
}

enum Input<'a> {
    Bytes(&'a [u8]),
    File(&'a Path),
}

/// Check the SDF model references in one SCIM Device representation.
pub struct ScimRequest<'a> {
    edition: ScimEdition,
    input: Input<'a>,
}

impl<'a> ScimRequest<'a> {
    pub fn new(edition: ScimEdition, device: &'a [u8]) -> Self {
        Self {
            edition,
            input: Input::Bytes(device),
        }
    }

    /// Read one explicitly supplied local Device file. Acquisition failures are reported
    /// as unavailable evidence. The path is not copied into the report.
    pub fn file(edition: ScimEdition, device: &'a Path) -> Self {
        Self {
            edition,
            input: Input::File(device),
        }
    }
}

/// What the check established at a Device location.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ScimStatus {
    Matched,
    Invalid,
    Unsupported,
    Missing,
    Ambiguous,
    Unavailable,
    Limited,
}

impl ScimStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Matched => "matched",
            Self::Invalid => "invalid",
            Self::Unsupported => "unsupported",
            Self::Missing => "missing",
            Self::Ambiguous => "ambiguous",
            Self::Unavailable => "unavailable",
            Self::Limited => "limited",
        }
    }

    fn disposition(self) -> Disposition {
        match self {
            Self::Matched => Disposition::Passed,
            Self::Invalid => Disposition::Failed,
            _ => Disposition::Undetermined,
        }
    }
}

/// An observed effective model coordinate. An unavailable link can have one
/// observed coordinate when other potential contributors could not be ruled out.
#[derive(Debug)]
pub struct ScimTarget {
    root: SourceId,
    pointer: String,
}

impl ScimTarget {
    pub fn root(&self) -> SourceId {
        self.root
    }

    pub fn pointer(&self) -> &str {
        &self.pointer
    }
}

#[derive(Debug)]
enum ModelEvidence {
    Target(ScimTarget),
    Competing {
        roots: [SourceId; 2],
        pointer: String,
    },
    Unavailable {
        source: Option<SourceId>,
        observed: Option<ScimTarget>,
    },
}

/// One Device-level finding or one link's result. Contains no raw Device values.
#[derive(Debug)]
pub struct ScimEntry {
    index: Option<u32>,
    pointer: String,
    status: ScimStatus,
    code: &'static str,
    message: &'static str,
    span: Option<Range<usize>>,
    model: Option<Box<ModelEvidence>>,
}

impl ScimEntry {
    fn new(pointer: String, status: ScimStatus, code: &'static str, message: &'static str) -> Self {
        Self {
            index: None,
            pointer,
            status,
            code,
            message,
            span: None,
            model: None,
        }
    }

    pub fn index(&self) -> Option<u32> {
        self.index
    }

    pub fn pointer(&self) -> &str {
        &self.pointer
    }

    pub fn status(&self) -> ScimStatus {
        self.status
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &'static str {
        self.message
    }

    pub fn span(&self) -> Option<Range<usize>> {
        self.span.clone()
    }

    pub fn target(&self) -> Option<&ScimTarget> {
        match self.model.as_deref()? {
            ModelEvidence::Target(target) => Some(target),
            ModelEvidence::Unavailable { observed, .. } => observed.as_ref(),
            ModelEvidence::Competing { .. } => None,
        }
    }

    /// Two sources that establish a conflict, and the effective pointer they share.
    pub fn competing(&self) -> Option<([SourceId; 2], &str)> {
        match self.model.as_deref()? {
            ModelEvidence::Competing { roots, pointer } => Some((*roots, pointer)),
            _ => None,
        }
    }

    /// One model source whose evidence prevented a determination, when known.
    pub fn unavailable_source(&self) -> Option<SourceId> {
        match self.model.as_deref()? {
            ModelEvidence::Unavailable { source, .. } => *source,
            _ => None,
        }
    }
}

/// Link counts are authoritative even when some details could not fit the report.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct ScimLinkCounts {
    pub total: u32,
    pub matched: u32,
    pub invalid: u32,
    pub undetermined: u32,
}

struct DeviceSource {
    id: SourceId,
    key: String,
    acquisition: &'static str,
    decode: &'static str,
    content_complete: bool,
    bytes: usize,
}

/// The association check, without retained Device JSON or link values.
pub struct ScimResult<'a> {
    catalogue: &'a Catalogue,
    edition: ScimEdition,
    device: DeviceSource,
    counts: ScimLinkCounts,
    errors: u32,
    incomplete_checks: u32,
    device_checks: u32,
    composition: crate::effective::CompositionUse,
    entries: Vec<ScimEntry>,
    omitted: u32,
    room: usize,
}

impl ScimResult<'_> {
    pub fn edition(&self) -> ScimEdition {
        self.edition
    }

    pub fn link_counts(&self) -> ScimLinkCounts {
        self.counts
    }

    pub fn complete(&self) -> bool {
        self.incomplete_checks == 0
    }

    pub fn disposition(&self) -> Disposition {
        if self.errors > 0 {
            Disposition::Failed
        } else if self.complete() {
            Disposition::Passed
        } else {
            Disposition::Undetermined
        }
    }

    pub fn entries(&self) -> impl ExactSizeIterator<Item = &ScimEntry> {
        self.entries.iter()
    }

    pub fn entries_omitted(&self) -> u32 {
        self.omitted
    }

    fn record(&mut self, entry: ScimEntry) {
        let disposition = entry.status.disposition();
        self.errors += u32::from(disposition == Disposition::Failed);
        self.incomplete_checks += u32::from(disposition == Disposition::Undetermined);
        if entry.index.is_some() {
            self.counts.total += 1;
            match disposition {
                Disposition::Passed => self.counts.matched += 1,
                Disposition::Failed => self.counts.invalid += 1,
                Disposition::Undetermined => self.counts.undetermined += 1,
            }
        } else {
            self.device_checks += 1;
        }
        if self.room >= 64
            && let Some(room) = self.room.checked_sub(report::entry_bytes(&entry, self))
        {
            self.room = room;
            self.entries.push(entry);
        } else {
            self.omitted += 1;
        }
    }
}

impl Catalogue {
    /// Resolve the Device's SDF model references in this catalogue's effective models.
    /// No link is fetched, and no unrelated model assessment is requested.
    pub fn check_scim(&self, request: ScimRequest<'_>) -> Result<ScimResult<'_>, &'static str> {
        if !self.sources().any(|source| source.role().is_model()) {
            return Err("at least one supplied model is required");
        }
        if self.attempt_count() >= self.limits.documents {
            return Err("SCIM Device exceeds the source attempt ceiling");
        }
        let reserve = self.reserve + 4096;
        let room = self
            .limits
            .report_bytes
            .checked_sub(reserve)
            .ok_or("report cannot retain its mandatory envelope")?;
        let id = SourceId(self.attempt_count() as u32 + 1);
        let key = (1..)
            .map(|number| format!("scim-device{number}"))
            .find(|key| self.retained_sources().all(|source| source.key() != key))
            .expect("finite supplied source keys");
        let mut result = ScimResult {
            catalogue: self,
            edition: request.edition,
            device: DeviceSource {
                id,
                key,
                acquisition: "supplied",
                decode: "unavailable",
                content_complete: false,
                bytes: 0,
            },
            counts: ScimLinkCounts::default(),
            errors: 0,
            incomplete_checks: 0,
            device_checks: 0,
            composition: Default::default(),
            entries: Vec::new(),
            omitted: 0,
            room,
        };
        result.check(request.input);
        Ok(result)
    }
}

impl ScimResult<'_> {
    fn check(&mut self, input: Input<'_>) {
        let catalogue = self.catalogue;
        let limits = &catalogue.limits;
        let bytes = match input {
            Input::Bytes(bytes) => Ok(bytes[..bytes.len().min(limits.document_bytes + 1)].to_vec()),
            Input::File(path) => {
                self.device.acquisition = "acquired";
                let mut bytes = Vec::new();
                File::open(path)
                    .and_then(|file| {
                        file.take(limits.document_bytes as u64 + 1)
                            .read_to_end(&mut bytes)
                    })
                    .map(|_| bytes)
            }
        };
        let Ok(bytes) = bytes else {
            self.device.acquisition = "failed";
            self.record(ScimEntry::new(
                String::new(),
                ScimStatus::Unavailable,
                "input.read",
                "Cannot read the Device file",
            ));
            return;
        };
        if bytes.len() > limits.document_bytes {
            self.record(ScimEntry::new(
                String::new(),
                ScimStatus::Limited,
                "operation.limit",
                "Device input exceeds the byte limit",
            ));
            return;
        }
        self.device.bytes = bytes.len();
        self.device.content_complete = true;
        let mut decode = Budget::new(limits);
        let parsed = parse_value(&bytes, true, limits, &mut decode);
        if parsed.errors > 0 || parsed.root.is_none() {
            self.device.decode = if parsed.errors > 0 {
                "rejected"
            } else {
                "unavailable"
            };
            let mut issues = parsed.issues.iter().chain(parsed.allocation_issue.iter());
            let invalid = issues
                .clone()
                .find(|issue| issue.error || issue.code == "input.encoding");
            if parsed.errors > 0 || invalid.is_some() {
                let mut entry = ScimEntry::new(
                    String::new(),
                    ScimStatus::Invalid,
                    invalid.map_or("scim.device_json", |issue| issue.code),
                    invalid.map_or("Device JSON was rejected", |issue| issue.reason),
                );
                entry.span = invalid.and_then(|issue| issue.span.clone());
                self.record(entry);
            }
            if parsed.limited {
                let limit = issues.rfind(|issue| issue.code == "operation.limit");
                let mut entry = ScimEntry::new(
                    String::new(),
                    ScimStatus::Limited,
                    "operation.limit",
                    limit.map_or("Device decoding exceeded a resource limit", |issue| {
                        issue.reason
                    }),
                );
                entry.span = limit.and_then(|issue| issue.span.clone());
                self.record(entry);
            }
            return;
        }
        self.device.decode = if parsed.issue_count == 0 {
            "usable"
        } else {
            "partial"
        };
        let device = Source::detached_json(self.device.id, bytes, parsed);
        let root = device.json().present().expect("decoded Device");
        let mut resolver = ScimResolver::new(catalogue, decode.work);
        let list = match link_list(root, &mut resolver, |entry| self.record(entry)) {
            Ok(Some(list)) => list,
            Ok(None) => return,
            Err(entry) => {
                self.record(entry);
                return;
            }
        };
        for (index, link) in list.json.children().enumerate() {
            let mut entry = check_link(link, &mut resolver, limits.pointer_bytes);
            entry.pointer = format!("{}/{index}", list.pointer);
            entry.index = Some(index as u32);
            self.record(entry);
        }
        self.composition = resolver.composition_use();
    }
}

fn schema_urn(left: &str, right: &str) -> bool {
    left.get(..9)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("urn:ietf:"))
        && left[9..] == right[9..]
}

/// Return the original recognized spelling for a location without retaining unrelated keys.
fn attribute<'a>(
    json: JsonView<'a>,
    parent: &str,
    name: &str,
    matches: impl Fn(&str, &str) -> bool,
) -> Result<Option<(&'a str, JsonView<'a>)>, ScimEntry> {
    let mut found = None;
    for member in json.children() {
        if let Some(key) = member.member_name().present()
            && matches(key, name)
        {
            if found.is_some() {
                return Err(ScimEntry::new(
                    format!("{parent}/{key}"),
                    ScimStatus::Invalid,
                    "scim.attribute_conflict",
                    "Competing spellings of a SCIM attribute or extension key",
                ));
            }
            found = Some((key, member));
        }
    }
    Ok(found)
}

struct LinkList<'a> {
    json: JsonView<'a>,
    pointer: String,
}

fn link_list<'a>(
    root: JsonView<'a>,
    resolver: &mut ScimResolver<'_>,
    mut record: impl FnMut(ScimEntry),
) -> Result<Option<LinkList<'a>>, ScimEntry> {
    let invalid = |pointer: String, message| {
        ScimEntry::new(pointer, ScimStatus::Invalid, "scim.device_shape", message)
    };
    let unavailable = |pointer: String, message| {
        ScimEntry::new(
            pointer,
            ScimStatus::Unavailable,
            "scim.association_unassigned",
            message,
        )
    };
    if root.kind() != JsonKind::Map {
        return Err(invalid(
            String::new(),
            "Expected one SCIM Device JSON object",
        ));
    }
    let (key, schemas) = attribute(root, "", "schemas", str::eq_ignore_ascii_case)?
        .ok_or_else(|| invalid("/schemas".into(), "The Device requires a schemas attribute"))?;
    let schemas_pointer = format!("/{key}");
    if schemas.kind() != JsonKind::Array || schemas.children().next().is_none() {
        return Err(invalid(
            schemas_pointer,
            "Expected a nonempty array of unique schema URIs",
        ));
    }
    let mut seen = HashSet::new();
    let mut schemas_usable = true;
    let mut problem = |entry| {
        schemas_usable = false;
        record(entry);
    };
    for (index, schema) in schemas.children().enumerate() {
        let location = || format!("{schemas_pointer}/{index}");
        if schema.kind() != JsonKind::String {
            problem(invalid(location(), "Expected a schema URI string"));
            continue;
        }
        let Some(uri) = schema.text().present() else {
            problem(ScimEntry::new(
                location(),
                ScimStatus::Unavailable,
                "input.unicode_unavailable",
                "Cannot decode the schema URI as Unicode text",
            ));
            continue;
        };
        if !resolver.charge(uri.len() * 8 + 1, 64) {
            problem(ScimEntry::new(
                location(),
                ScimStatus::Limited,
                "operation.limit",
                "Schema URI check exceeded the work or storage limit",
            ));
            continue;
        }
        if !valid_uri(uri) {
            problem(invalid(location(), "Malformed schema URI"));
            continue;
        }
        let identity = if schema_urn(uri, DEVICE) {
            DEVICE
        } else if schema_urn(uri, EXTENSION) {
            EXTENSION
        } else {
            uri
        };
        if !seen.insert(identity) {
            problem(invalid(location(), "Repeated schema URI"));
        }
    }
    if !schemas_usable {
        return Ok(None);
    }
    if !seen.contains(DEVICE) {
        return Err(invalid(
            schemas_pointer,
            "The schemas array must declare the core Device schema",
        ));
    }
    let Some((key, extension)) = attribute(root, "", EXTENSION, schema_urn)? else {
        return if seen.contains(EXTENSION) {
            Err(unavailable(
                format!("/{EXTENSION}"),
                "The declared SDF extension object is absent",
            ))
        } else {
            Ok(None)
        };
    };
    let extension_pointer = format!("/{key}");
    if !seen.contains(EXTENSION) {
        return Err(invalid(
            extension_pointer,
            "The SDF extension object requires a schema declaration",
        ));
    }
    if extension.kind() != JsonKind::Map {
        return Err(invalid(
            extension_pointer,
            "Expected an SDF extension object",
        ));
    }
    let Some((key, json)) = attribute(
        extension,
        &extension_pointer,
        "sdf",
        str::eq_ignore_ascii_case,
    )?
    else {
        return Err(unavailable(
            format!("{extension_pointer}/sdf"),
            "The sdf attribute with SDF model references is absent",
        ));
    };
    let pointer = format!("{extension_pointer}/{key}");
    match json.kind() {
        JsonKind::Array if json.children().next().is_some() => Ok(Some(LinkList { json, pointer })),
        JsonKind::Array | JsonKind::Null => Err(unavailable(
            pointer,
            "The sdf attribute with SDF model references is empty or unassigned",
        )),
        _ => Err(invalid(
            pointer,
            "Expected an array of SDF model reference strings",
        )),
    }
}

fn check_link(
    link: JsonView<'_>,
    resolver: &mut ScimResolver<'_>,
    pointer_limit: usize,
) -> ScimEntry {
    use ScimStatus::*;
    let decision = |status, code, message| ScimEntry::new(String::new(), status, code, message);
    if link.kind() != JsonKind::String {
        return decision(
            Invalid,
            "scim.link_type",
            "Expected an SDF model reference as a URI string",
        );
    }
    let Some(text) = link.text().present() else {
        return decision(
            Unavailable,
            "input.unicode_unavailable",
            "Cannot decode the SDF model reference as Unicode text",
        );
    };
    let limit = || {
        decision(
            Limited,
            "operation.limit",
            "SDF model reference check exceeded a size, work or storage limit",
        )
    };
    if !resolver.charge(8 * text.len() + 1, 0) {
        return limit();
    }
    let absolute = valid_uri(text);
    if !absolute && !valid_relative_reference(text) {
        return decision(
            Invalid,
            "scim.link_uri",
            "Malformed URI in the SDF model reference",
        );
    }
    let Some((namespace, fragment)) = text.split_once('#') else {
        return decision(
            Unsupported,
            "scim.fragment_unsupported",
            "An SDF model reference needs a JSON Pointer fragment",
        );
    };
    if !fragment.starts_with('/')
        && !fragment
            .get(..3)
            .is_some_and(|start| start.eq_ignore_ascii_case("%2f"))
    {
        return decision(
            Unsupported,
            "scim.fragment_unsupported",
            "The SDF model reference fragment does not select a JSON Pointer",
        );
    }
    if !resolver.charge(4 * fragment.len() + 1, fragment.len()) {
        return limit();
    }
    let Ok(pointer) = String::from_utf8(decode_fragment(fragment).expect("validated URI fragment"))
    else {
        return decision(
            Invalid,
            "scim.link_pointer",
            "The JSON Pointer fragment is not UTF-8",
        );
    };
    if pointer.len() > pointer_limit {
        return limit();
    }
    if validate_pointer(&pointer).is_err() {
        return decision(
            Invalid,
            "scim.link_pointer",
            "Malformed JSON Pointer fragment",
        );
    }
    if !absolute {
        return decision(
            Unsupported,
            "scim.namespace_unsupported",
            "An SDF model reference needs an absolute namespace URI",
        );
    }

    let coordinate = resolver.select(namespace, &pointer);
    let (mut entry, evidence) = match coordinate {
        GlobalCoordinate::Found(root, Some(Class::Thing | Class::Object)) => (
            decision(
                Matched,
                "scim.target_matched",
                "Matched a supplied sdfThing or sdfObject definition",
            ),
            ModelEvidence::Target(ScimTarget { root, pointer }),
        ),
        GlobalCoordinate::Found(root, _) => (
            decision(
                Unsupported,
                "scim.target_class",
                "Only Thing and Object targets are supported",
            ),
            ModelEvidence::Target(ScimTarget { root, pointer }),
        ),
        GlobalCoordinate::Missing => {
            return decision(
                Missing,
                "scim.target_missing",
                "No supplied model contains this global coordinate",
            );
        }
        GlobalCoordinate::Ambiguous(roots) => (
            decision(
                Ambiguous,
                "scim.target_ambiguous",
                "Multiple supplied models contain this global coordinate",
            ),
            ModelEvidence::Competing { roots, pointer },
        ),
        GlobalCoordinate::Unavailable {
            blocked,
            observed,
            reason,
        } => (
            decision(Unavailable, "scim.model_unavailable", reason),
            ModelEvidence::Unavailable {
                source: blocked,
                observed: observed.map(|root| ScimTarget { root, pointer }),
            },
        ),
        GlobalCoordinate::Limited => return limit(),
    };
    entry.model = Some(Box::new(evidence));
    entry
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limits, SourceInput};

    #[test]
    fn zero_links_pass_after_model_decoding_exhausts_its_work() {
        let limits = Limits::default().decoding_work(2000);
        let mut model = b"{}".to_vec();
        model.resize(limits.work, b' ');
        let catalogue =
            Catalogue::with_limits(&[SourceInput::supplied("model", &model)], limits).unwrap();
        assert_eq!(catalogue.decoding_work_remaining, 0);
        let device = format!(r#"{{"schemas":["{DEVICE}"]}}"#);
        let result = catalogue
            .check_scim(ScimRequest::new(ScimEdition::Draft13, device.as_bytes()))
            .unwrap();
        assert_eq!(result.disposition(), Disposition::Passed);
        assert!(result.complete());
        assert_eq!(result.link_counts().total, 0);
    }
}
