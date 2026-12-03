//! BLE structure from draft-ietf-asdf-sdf-protocol-mapping-13, Sections 3 and 4.1
//! and Appendix A. Only the resolved affordance view supplies mapping values.
use super::{CheckView, Checker, Rule};
use crate::{Class, Field, JsonKind, OriginKind, inventory::Requirement, role::Role};

pub(super) const DRAFT: &str = "draft-ietf-asdf-sdf-protocol-mapping-13";
pub(super) const CITATION: &str =
    "draft-ietf-asdf-sdf-protocol-mapping-13 Sections 3 and 4.1; Appendix A";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Member {
    Service,
    Characteristic,
    Read,
    Write,
    Type,
}

impl Member {
    fn name(self) -> &'static str {
        match self {
            Self::Service => "serviceID",
            Self::Characteristic => "characteristicID",
            Self::Read => "read",
            Self::Write => "write",
            Self::Type => "type",
        }
    }
}

const IDENTIFIERS: [Member; 2] = [Member::Service, Member::Characteristic];

#[derive(Clone, Copy)]
pub(crate) enum Condition {
    Container,
    Map,
    Placement,
    Missing(Member, bool),
    Extra,
    Identifier,
    EventType,
    Unavailable,
}

impl Condition {
    pub(super) fn code(self) -> &'static str {
        match self {
            Self::Container => "protocol_mapping.container",
            Self::Map => "protocol_mapping.ble_map",
            Self::Placement => "protocol_mapping.ble_placement",
            Self::Missing(..) => "protocol_mapping.ble_missing_member",
            Self::Extra => "protocol_mapping.ble_extra_member",
            Self::Identifier => "protocol_mapping.ble_identifier",
            Self::EventType => "protocol_mapping.ble_event_type",
            Self::Unavailable => "protocol_mapping.ble_unavailable",
        }
    }

    pub(super) fn message(self) -> &'static str {
        match self {
            Self::Container => "sdfProtocolMap must be a JSON object",
            Self::Map => "The BLE mapping must be a JSON object",
            Self::Placement => "BLE mappings are allowed on Properties and Events",
            Self::Missing(Member::Service, _) => "The BLE mapping requires serviceID",
            Self::Missing(Member::Characteristic, _) => "The BLE mapping requires characteristicID",
            Self::Missing(Member::Read, _) => "The split BLE Property mapping requires read",
            Self::Missing(Member::Write, _) => "The split BLE Property mapping requires write",
            Self::Missing(Member::Type, _) => "The BLE Event mapping requires type",
            Self::Extra => "This member is outside the BLE mapping's allowed fields",
            Self::Identifier => "A BLE serviceID or characteristicID must contain text",
            Self::EventType => {
                "The BLE Event type must be gatt, advertisements or connection_events"
            }
            Self::Unavailable => "The effective BLE mapping could not be fully read",
        }
    }

    pub(super) fn severity(self) -> &'static str {
        match self {
            Self::Unavailable => "incomplete",
            _ => "error",
        }
    }

    pub(super) fn trailing(self) -> Option<&'static str> {
        if let Self::Missing(member, true) = self {
            Some(member.name())
        } else {
            None
        }
    }
}

/// The small closed-map key sets are fixed by the draft. A slot may retain a
/// deleted member to give an editable source for its absence.
struct Members<'a, 'view, const N: usize> {
    fields: [Option<CheckView<'a, 'view>>; N],
    complete: bool,
}

impl<'a, 'view> Checker<'a, 'view, '_> {
    /// Returns None when this quality still needs ordinary vocabulary assessment.
    pub(super) fn mapping_field(
        &mut self,
        field: CheckView<'a, 'view>,
        key: &str,
        role: Role,
    ) -> Option<bool> {
        if self.result.protocol_mapping.is_none() || key != "sdfProtocolMap" {
            return None;
        }
        if mapping_position(role) {
            return Some(self.protocol_mapping(field, role));
        }
        if role == Role::Data && self.alternative.is_some() {
            match self.shared_alternative_mapping(field) {
                Ok(true) => return Some(true),
                Err(()) => return Some(false),
                Ok(false) => {}
            }
        }
        None
    }

    fn shared_alternative_mapping(&mut self, field: CheckView<'a, 'view>) -> Result<bool, ()> {
        let CheckView::Effective { model, mut node } = field else {
            return Ok(false);
        };
        // A synthetic alternative copies the shared qualities of its owner.
        // Follow only inherited copies of the very same authored member.
        while model.nodes[node].kind == OriginKind::Inherited {
            let Some(container) = model.nodes[node]
                .parent
                .and_then(|branch| model.nodes[branch].parent)
                .filter(|&container| {
                    matches!(model.nodes[container].key, Some("enum" | "sdfChoice"))
                })
            else {
                break;
            };
            let Some(owner) = model.nodes[container].parent else {
                break;
            };
            let source = model.nodes[node].source;
            let mut shared = None;
            for quality in (CheckView::Effective { model, node: owner }).children() {
                let name = quality.member_name().present();
                if !self.debit(quality, name.map_or(1, |key| key.len() + 1)) {
                    return Err(());
                }
                if name == Some("sdfProtocolMap")
                    && quality.source().source_id() == source.source_id()
                    && quality.source().node == source.node
                {
                    let CheckView::Effective { node, .. } = quality else {
                        unreachable!("effective alternative owner's quality");
                    };
                    shared = Some(node);
                    break;
                }
            }
            let Some(shared) = shared else {
                break;
            };
            if model.nodes[owner].role.is_some_and(mapping_position) {
                return Ok(true);
            }
            node = shared;
        }
        Ok(false)
    }

    pub(super) fn mapping_unfinished(&mut self, view: CheckView<'a, 'view>, role: Role) {
        // An unavailable grouping can conceal affordances. Data-only branches
        // cannot affect which BLE maps are present or what they contain.
        if (mapping_position(role) || role.allows(Class::Property))
            && view.effective().is_some()
            && let Some(summary) = &mut self.result.protocol_mapping
        {
            summary.complete = false;
        }
    }

    fn protocol_mapping(&mut self, map: CheckView<'a, 'view>, role: Role) -> bool {
        // The source pass establishes the extension position. The effective pass
        // decides which entries survived composition and owns their diagnostics.
        self.result
            .coverage
            .observe(Requirement::M033, super::Assessed);
        let CheckView::Effective { .. } = map else {
            return true;
        };
        if map.unavailable() {
            self.mapping_condition(map, Condition::Unavailable);
            return true;
        }
        if map.kind() != JsonKind::Map {
            self.mapping_condition(map, Condition::Container);
            self.mapping_checked(true);
            return true;
        }
        for entry in map.children() {
            let name = entry.member_name().present();
            if !self.debit(entry, name.map_or(1, |key| key.len() + 1)) {
                return false;
            }
            match name {
                Some("ble") => {
                    let complete = match role {
                        Role::Definition(Class::Property) => self.property(entry),
                        Role::Definition(Class::Event) => self.event(entry),
                        Role::Definition(Class::Action) => {
                            self.mapping_condition(entry, Condition::Placement);
                            true
                        }
                        _ => unreachable!("protocol mapping affordance role"),
                    };
                    self.mapping_checked(complete);
                }
                Some(_) => {
                    self.result
                        .coverage
                        .observe(Requirement::M028, super::Undetermined);
                    self.optional_vocabulary(entry);
                }
                None => self.mapping_condition(entry, Condition::Unavailable),
            }
        }
        !self.result.work_limited
    }

    fn property(&mut self, map: CheckView<'a, 'view>) -> bool {
        let names = [
            Member::Service,
            Member::Characteristic,
            Member::Read,
            Member::Write,
        ];
        let Some(members) = self.mapping_members(map, names) else {
            return !map.unavailable() && map.kind() != JsonKind::Map;
        };
        let [service, characteristic, read, write] = members.fields;
        let has_shared = [service, characteristic].into_iter().flatten().any(present);
        let has_split = [read, write].into_iter().flatten().any(present);
        if !members.complete && !has_shared && !has_split {
            return false;
        }
        // Use the surviving shape. If both branches were deleted and no shared
        // identifiers replaced them, report the deleted read/write source values.
        let split = has_split || !has_shared && (read.is_some() || write.is_some());
        let mut complete = members.complete;
        if split {
            self.extra_members([service, characteristic]);
            for (name, value) in [(Member::Read, read), (Member::Write, write)] {
                if let Some(value) = self.required_member(map, name, value, members.complete) {
                    complete &= self.identifiers(value);
                }
            }
        } else {
            complete &= self.check_identifiers(map, [service, characteristic], members.complete);
        }
        complete
    }

    fn event(&mut self, map: CheckView<'a, 'view>) -> bool {
        let Some(members) =
            self.mapping_members(map, [Member::Type, Member::Service, Member::Characteristic])
        else {
            return !map.unavailable() && map.kind() != JsonKind::Map;
        };
        let [event_type, service, characteristic] = members.fields;
        let Some(event_type) =
            self.required_member(map, Member::Type, event_type, members.complete)
        else {
            return members.complete;
        };
        match readable_text(event_type) {
            Field::Present("gatt") => {
                self.check_identifiers(map, [service, characteristic], members.complete)
            }
            Field::Present("advertisements" | "connection_events") => {
                self.extra_members([service, characteristic]);
                members.complete
            }
            Field::Unavailable(_) => {
                self.mapping_condition(event_type, Condition::Unavailable);
                false
            }
            _ => {
                self.mapping_condition(event_type, Condition::EventType);
                members.complete
            }
        }
    }

    fn identifiers(&mut self, map: CheckView<'a, 'view>) -> bool {
        if let Some(members) = self.mapping_members(map, IDENTIFIERS) {
            self.check_identifiers(map, members.fields, members.complete)
        } else {
            !map.unavailable() && map.kind() != JsonKind::Map
        }
    }

    fn check_identifiers(
        &mut self,
        map: CheckView<'a, 'view>,
        fields: [Option<CheckView<'a, 'view>>; 2],
        identities_complete: bool,
    ) -> bool {
        let mut complete = identities_complete;
        for (name, value) in IDENTIFIERS.into_iter().zip(fields) {
            if let Some(value) = self.required_member(map, name, value, identities_complete) {
                match readable_text(value) {
                    Field::Present(_) => {}
                    Field::Unavailable(_) => {
                        self.mapping_condition(value, Condition::Unavailable);
                        complete = false;
                    }
                    Field::Absent => self.mapping_condition(value, Condition::Identifier),
                }
            }
        }
        complete
    }

    fn mapping_members<const N: usize>(
        &mut self,
        map: CheckView<'a, 'view>,
        names: [Member; N],
    ) -> Option<Members<'a, 'view, N>> {
        if map.unavailable() {
            self.mapping_condition(map, Condition::Unavailable);
            return None;
        }
        if map.kind() != JsonKind::Map {
            self.mapping_condition(map, Condition::Map);
            return None;
        }
        let CheckView::Effective { model, node } = map else {
            unreachable!("BLE mapping values are effective");
        };
        let mut members = Members {
            fields: [None; N],
            complete: true,
        };
        let mut current = model.nodes[node].first;
        while let Some(node) = current {
            let child = CheckView::Effective { model, node };
            let key = model.nodes[node].key;
            current = model.nodes[node].next;
            if !self.debit(child, key.map_or(1, |key| key.len() + 1)) {
                return None;
            }
            if let Some(key) = key {
                if let Some(index) = names.iter().position(|name| name.name() == key) {
                    members.fields[index] = Some(child);
                } else if present(child) {
                    self.mapping_condition(child, Condition::Extra);
                }
            } else if present(child) {
                members.complete = false;
                self.mapping_condition(child, Condition::Unavailable);
            }
        }
        Some(members)
    }

    fn required_member(
        &mut self,
        map: CheckView<'a, 'view>,
        member: Member,
        field: Option<CheckView<'a, 'view>>,
        identities_complete: bool,
    ) -> Option<CheckView<'a, 'view>> {
        match field {
            Some(value) if present(value) => return Some(value),
            Some(deleted) => self.mapping_condition(deleted, Condition::Missing(member, false)),
            None if identities_complete => {
                self.mapping_condition(map, Condition::Missing(member, true))
            }
            None => {}
        }
        None
    }

    fn extra_members<const N: usize>(&mut self, fields: [Option<CheckView<'a, 'view>>; N]) {
        for extra in fields.into_iter().flatten().filter(|value| present(*value)) {
            self.mapping_condition(extra, Condition::Extra);
        }
    }

    fn mapping_condition(&mut self, value: CheckView<'a, 'view>, condition: Condition) {
        let summary = self
            .result
            .protocol_mapping
            .as_mut()
            .expect("requested mapping");
        summary.errors += u32::from(condition.severity() == "error");
        summary.complete &= !matches!(condition, Condition::Unavailable);
        self.record(value, Rule::ProtocolMapping(condition));
    }

    fn mapping_checked(&mut self, complete: bool) {
        let summary = self
            .result
            .protocol_mapping
            .as_mut()
            .expect("requested mapping");
        summary.checked += u32::from(complete);
        summary.complete &= complete;
    }
}

fn present(view: CheckView<'_, '_>) -> bool {
    matches!(view, CheckView::Effective { model, node } if !model.nodes[node].deleted)
}

fn mapping_position(role: Role) -> bool {
    matches!(
        role,
        Role::Definition(Class::Property | Class::Action | Class::Event)
    )
}

fn readable_text<'a>(view: CheckView<'a, '_>) -> Field<&'a str> {
    if view.unavailable() || view.kind() == JsonKind::String {
        view.text()
    } else {
        Field::Absent
    }
}
