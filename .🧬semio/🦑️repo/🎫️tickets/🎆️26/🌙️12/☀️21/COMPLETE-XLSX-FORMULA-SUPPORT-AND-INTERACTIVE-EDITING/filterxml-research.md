# FILTERXML local subset

The implementation uses the repository XML parser and supports unnamespaced absolute or relative child paths, descendant steps and a terminal attribute. One matched element returns its concatenated descendant text. Multiple matches, predicates, namespace-qualified input and larger inputs return unsupported, preserving the need for an array owner rather than caching a misleading scalar. DTD and entity declarations are rejected, and traversal consumes calculation work.

The language-neutral fixture covers child and descendant selection, attribute and escaped text, missing paths and malformed XML. Python ElementTree independently checked the four selections and two error cases. An isolated Rust harness tested the actual path-selection module with a mocked parser; full native integration with the repository parser remains necessary.

Later descendant steps exclude their current context node; repeated nested selections that would duplicate nodes return unsupported. Namespace bindings and numeric-looking results are unsupported. LibreOffice returns numeric-looking XML as text, while [Microsoft documents locale-dependent result parsing](https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.filterxml), so the latter needs explicit locale handling before support. LibreOffice matches the five remaining numeric-free scalar examples.
