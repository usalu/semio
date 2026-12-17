# Committed Descriptor Dialect Census

Read-only JSON scan of all 75 registered catalog rows and each committed component descriptor: all 75 descriptors were present; 155 `role=editor` apps declare 100 artifact kinds. Seventeen kinds have multiple editor rows. Grouping by exact `(artifactKind, standard, subset)` gives exactly two duplicate coordinates, both cross-plugin:

- `s.sourcing.curation@1/*#editor`: `demonstrator`, `sourcing`.
- `s.process.process3d@1/*#editor`: `demonstrator`, `process`.

The other 15 multi-editor kinds occur within one plugin each, with distinct full coordinates: IFC, ZIP, STEP, DWG, JPEG, TIFF, GIF, SVG, DOCX, PPTX, XLSX, PDF, Semio, JSON and XML. In particular JSON `rfc8259/*` and `rfc8259/i-json`, and XML `1.0/*` and `1.0/valid`, are distinct. A kind-only selector is ambiguous for these rows; exact coordinate separates them as literal coordinates, while any wildcard-matching semantics need separate validation. Exact coordinate alone cannot select a plugin for the two duplicate cases; routing must additionally use an authoritative plugin/activation choice or reject ambiguity. This census compares literal descriptor declarations, not runtime activation, schemas' semantic equivalence, or actual create success. No product files or builds were touched.
