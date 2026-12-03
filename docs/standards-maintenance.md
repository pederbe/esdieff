# Review SDF standards updates

Review upstream changes once a week and keep the dated standards table in
[issue #11](https://github.com/pederbe/esdieff/issues/11) current. This review
runs independently of release-plz and Esdieff's offline checks.

1. Look for new work, revisions and publications on the [ASDF working-group
   list](https://datatracker.ietf.org/wg/asdf/documents/). Use its [Atom
   feed](https://datatracker.ietf.org/group/asdf/documents/feed/) for notices.
2. Check [RFC 9880 errata](https://errata.rfc-editor.org/search/?rfc_number=9880)
   for verified corrections and look for changes in the [IANA SDF
   registries](https://www.iana.org/assignments/sdf), the [SenML unit
   registries](https://www.iana.org/assignments/senml), and the [content-format
   registries](content-format-contract.md#recorded-primary-editions).
3. Compare changed rules and examples with the recorded edition and the
   affected checks. Record the review date, upstream and supported editions,
   and what to adopt, investigate or defer. Link an implementation issue when
   a change affects Esdieff. Apply verified corrections and registry changes
   through the [recorded standards baseline](adr/0002-recorded-standards-baseline.md).

Keep a draft selector tied to one exact revision. If a later revision is
adopted, give it its own selector and check whether existing plans or users
need continued support for the older edition. For exact historical replay,
keep the Esdieff release as well as the edition, check plan and supplied
documents.

<a id="protocol-mapping-draft-12-to-13"></a>

## SDF Protocol Mapping revisions 12 and 13

Reviewed the SDF Protocol Mapping Internet-Draft on 3 December 2026 against
[revision 12](https://www.ietf.org/archive/id/draft-ietf-asdf-sdf-protocol-mapping-12.html),
[revision 13](https://www.ietf.org/archive/id/draft-ietf-asdf-sdf-protocol-mapping-13.html)
and the [document history](https://datatracker.ietf.org/doc/draft-ietf-asdf-sdf-protocol-mapping/history/).

- Section 3 of revision 13 explicitly allows several protocol entries in one
  `sdfProtocolMap` and advises skipping unsupported protocols. Appendix B replaces
  the exclusive alternatives for Property and Event protocol maps with
  separate entries in one object. Esdieff checks the BLE entry and leaves its
  siblings outside the BLE result.
- Section 3.2 and Figure 14 continue to apply composition before checking the
  map. Revision 13 explains the same Zigbee example's decimal identifiers. The
  BLE CDDL and Property and Event examples in Section 4.1 retain their
  structure even though the Bluetooth Core reference moves from 5.3 to 7.0.
  Zigbee Event prose also clarifies which fields are optional. That falls
  outside the selected BLE check.
- The [pinned upstream thermometer](https://github.com/ietf-wg-asdf/asdf-nipc/blob/7a54f0d031f737c3f5052e1e14287b20d21477ee/nipc-sdf-example/thermometer.sdf.json)
  supplies shared Property maps and all three Event forms. The
  [protocol mapping tests](../tests/protocol_mapping.rs) also cover mixed
  protocols, split Properties and composed changes.

Adopt `ble@draft-13` for opt-in structural checks on resolved Properties
and Events in direct checks and saved plans. The IANA registry and BLE entry
are still proposed by the draft. Revisit stable registered support once the
specification is approved or published, `ble` is registered and recurring
model use establishes the need. Revision 13 preserves the BLE mapping shapes,
so the implementation starts with a single selector for revision 13.
