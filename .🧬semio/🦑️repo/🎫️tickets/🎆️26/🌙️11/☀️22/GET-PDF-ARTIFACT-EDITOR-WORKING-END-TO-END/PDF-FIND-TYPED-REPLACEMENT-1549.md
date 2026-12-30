# Explicit Replace Hit payload

Replace Hit now constructs a dedicated payload and deserializes that same shape on replay. A replacement must be explicitly supplied as text. The empty string still means delete the matched text. Missing or mistyped replacement values can no longer become deletions through a default. The change also validates the optional case flag, requires the original unsigned offset, rejects duplicate and extraneous fields in replay, and retains the matching page/object check.

The Rust regression covers an explicit deletion, missing and malformed inputs, duplicate replacement text and extra fields. The pinned Rust parser accepted the action, declaration and regression, and extracted action argument readers passed the pinned type check. The independent Python duplicate-aware oracle exercised eighteen neutral cases, including empty deletion verified by pypdf and PyMuPDF on identical text on two pages. [Neutral contract and reader tests](FIND-ADDRESS-ORACLE.md)

These checks do not prove that the matched object still belongs to the earlier committed render frame or originating window. The fresh editor build and mounted browser qualification are pending. [Page guard](PDF-FIND-PAGE-ADDRESS-1546.md) [Owner trace](PDF-FIND-DIRECT-OWNER-ROUTER.md)
