# Domain docs

Use a single context for Esdieff: `GLOSSARY.md` at the repository root and architecture decision records in `docs/adr/`.

## Before exploring

Read `GLOSSARY.md` and the ADRs relevant to the area being explored.

Add or update terms when a change needs new domain language. Record a design
decision when its rationale and consequences will help future contributors.

## Vocabulary

Use the glossary's terms when naming domain concepts in issues, code, tests and
proposals. If a needed concept is missing, reconsider the name or explain the
proposed term alongside the change.

When a rule comes from an Internet-Draft, name the document and link the exact
revision on first mention, for example [SDF Protocol Mapping Internet-Draft,
revision 13](https://www.ietf.org/archive/id/draft-ietf-asdf-sdf-protocol-mapping-13.html).
Use the revision number in prose and preserve the full identifier in citations
that need it. Name published RFCs by number. Describe Esdieff support as merged
or released, and use the IANA registry to verify registration claims.

## ADR conflicts

Surface any conflict with an existing ADR explicitly, naming the ADR and explaining why the decision may need to be revisited. Follow the maintainer's decision process before changing a settled design.
