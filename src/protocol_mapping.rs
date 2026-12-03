//! Edition selection and aggregate results for opt-in protocol mapping checks.
use std::str::FromStr;

/// The exact protocol mapping rules requested by a check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ProtocolMapping {
    BleDraft13,
}

impl ProtocolMapping {
    /// The stable selector used by the command and saved check plans.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BleDraft13 => "ble@draft-13",
        }
    }

    /// The Internet-Draft title and revision for human reports.
    pub fn document_revision(self) -> &'static str {
        match self {
            Self::BleDraft13 => "SDF Protocol Mapping Internet-Draft, revision 13",
        }
    }
}

impl FromStr for ProtocolMapping {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ble@draft-13" => Ok(Self::BleDraft13),
            _ => Err("supported protocol mapping edition is ble@draft-13"),
        }
    }
}

/// Whether the mapping check independently covers all supplied models or selected roots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ProtocolMappingScope {
    Catalogue,
    Selected,
}

impl ProtocolMappingScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Catalogue => "catalogue",
            Self::Selected => "selected",
        }
    }
}

/// The mapping verdict independent of other requested assessments and warning policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ProtocolMappingStatus {
    NotApplicable,
    Passed,
    Failed,
    Undetermined,
}

impl ProtocolMappingStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotApplicable => "not_applicable",
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Undetermined => "undetermined",
        }
    }
}

/// The result for the chosen mapping edition and check scope. Failed checks can
/// also be incomplete when available evidence establishes only part of the scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProtocolMappingSummary {
    edition: ProtocolMapping,
    scope: ProtocolMappingScope,
    pub(crate) complete: bool,
    pub(crate) checked: u32,
    pub(crate) errors: u32,
}

impl ProtocolMappingSummary {
    pub(crate) fn new(edition: ProtocolMapping, selected: bool) -> Self {
        Self {
            edition,
            scope: if selected {
                ProtocolMappingScope::Selected
            } else {
                ProtocolMappingScope::Catalogue
            },
            complete: true,
            checked: 0,
            errors: 0,
        }
    }

    pub fn edition(self) -> ProtocolMapping {
        self.edition
    }

    pub fn scope(self) -> ProtocolMappingScope {
        self.scope
    }

    pub fn status(self) -> ProtocolMappingStatus {
        if self.errors > 0 {
            ProtocolMappingStatus::Failed
        } else if !self.complete {
            ProtocolMappingStatus::Undetermined
        } else if self.checked == 0 {
            ProtocolMappingStatus::NotApplicable
        } else {
            ProtocolMappingStatus::Passed
        }
    }

    pub fn complete(self) -> bool {
        self.complete
    }

    /// The number of settled BLE mappings and malformed mapping containers.
    pub fn checked(self) -> u32 {
        self.checked
    }

    /// Definite mapping findings, including findings at unsettled sites.
    pub fn errors(self) -> u32 {
        self.errors
    }

    pub(crate) fn wire(self) -> serde_json::Value {
        serde_json::json!({
            "edition": self.edition().as_str(),
            "scope": self.scope().as_str(),
            "status": self.status().as_str(),
            "complete": self.complete(),
            "checked": self.checked(),
            "errors": self.errors(),
        })
    }
}
