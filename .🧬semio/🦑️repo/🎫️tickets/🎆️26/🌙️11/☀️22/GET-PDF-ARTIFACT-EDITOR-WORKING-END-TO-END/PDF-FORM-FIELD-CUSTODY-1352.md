# Form field identity and inherited read-only flags

The widget inspector and fill command now resolve a qualified field name through the same form model. The lookup refuses ambiguous names. The inspector also checks the actual widget's page and annotation slot against the field. Read-only text, choice and button fields show a localized value without a fill target. Read-only password text is hidden, editable password controls use the password input type, and oversized password text is hidden in the fallback row. Selected choice lists show the first label and the count of additional selections in the read-only row.

The regular reader, bounded reader and graph projection now resolve each field's flags from its nearest declaration. An explicit zero takes precedence over a parent's read-only setting. The bounded reader uses the existing canonical parent record, so it needs no new traversal frame or retained-memory allocation. Compact export writes zero when it must override a nonzero parent and omits a redundant equal declaration.

Two field-identity source checks and two ingress/export source checks passed after initially failing. pypdf and PyMuPDF agreed on the exact flags, field types, widget slots and values of eight explicit-field controls. Earlier two-reader fixtures verified absent child flags and explicit zero. Product Rust files parsed with the pinned compiler. The extracted qualified-name lookup and read-only presentation type-checked with model stubs and code generation disabled. The new native regressions cover the bounded import, cold import, compact export, reopen, graph projection, and actual inspector row selection. Those regressions still need package execution. The fresh browser build and independent checking of the product's saved output are pending; the compact fixture does not establish incremental Save behavior.

- [Explicit field vectors](form-widget-readonly-vectors.json)
- [pypdf and MuPDF oracle](form-widget-readonly-oracle.py)
- [Field identity regression](form-widget-readonly.test.mjs)
- [Ingest and export source regressions](form-inherited-runtime.test.mjs)
- [Independent inheritance fixture](inherited-form-flag-fixture.py)
