# 0062: Nested sdfRef expansion

## Context

[RFC 9880 Section 4.4](https://www.rfc-editor.org/rfc/rfc9880.html#section-4.4)
describes copying the target of an `sdfRef` and applying
[JSON Merge Patch](https://www.rfc-editor.org/rfc/rfc7396.html#section-2).
[ADR 0036](0036-copied-reference-relocation.md) treated a pointer into a
copied definition as a pointer into its new location. Changing a local data
definition could therefore change every copied Property that used the
original data definition.

In [his reply to the ASDF working group on 31 December 2026](https://mailarchive.ietf.org/arch/msg/asdf/J8FSeofzt6QyoTWnPLeNt7uENkE/),
RFC 9880 co-editor Michael Koster explained the order of operations for this
case. We adopt that reading as an interpretation under
[ADR 0002](0002-recorded-standards-baseline.md).

## Decision

Resolve a target's nested `sdfRef` in the document that supplied that
reference, as if expansion had finished before the enclosing patch. Apply
this rule at every level of reuse, including target root chains, supplied
documents and Context definitions.

Suppose `Base/value` references `#/sdfObject/Base/sdfData/measurement`,
whose minimum is 0. `Device` copies `Base` and raises its local
`measurement` minimum to 10.

| Effective definition in Device | Minimum | Does it admit 5? |
| --- | ---: | --- |
| `sdfData/measurement` | 10 | No |
| `sdfProperty/value` | 0 | Yes |

To give `value` a minimum of 10, patch the Property directly or set its
`sdfRef` to `#/sdfObject/Device/sdfData/measurement`. A new reference
uses the document that wrote the patch. Changing a description leaves the
reference's source intact. Removing the local measurement leaves the
expanded Property intact.

This supersedes internal `sdfRef` relocation in ADR 0036 and the corresponding
ordering and target selection in [ADR 0020](0020-owned-effective-views-and-nearest-origins.md)
and [ADR 0023](0023-supplied-global-composition-and-dependency-scope.md).
The authoring document still supplies CURIE prefixes. Explicit pointers
still select in the resolved model, including declarations created by a
copy. The clarification addresses question 1 only. A copied `sdfRequired`
pointer survives composition and still selects the declaration at the
relocated coordinate under ADR 0036.

## Implementation and tradeoffs

The resolver expands only what the requested operation needs. It keeps
each reference's author and applies the surviving patches to the selected
content. A null patch for the already consumed `sdfRef` member leaves its
expansion intact. If a patch removes a map and a later patch recreates it,
the new map starts empty. Preserving these distinctions lets the resolver
defer expansion without changing Merge Patch order.

Eagerly expanding the whole source would visit unavailable references in
declarations the importer deletes. Deferring the work preserves
[scoped failures](0006-scoped-reference-failures.md), source locations and
the shared processing limits. It also avoids a second lookup through the
importer, which could previously introduce a cycle.

Reports record `nested-sdfref-expansion/1` when a copied `sdfRef` selects
a target. The [report contract](../report-contract.md) lists the separate
uses of `copied-reference-relocation/1`. The two can occur together.
