# Linked media trait repair

The g1-m21 live artifact-app-trait file (SHA-256 `49df9b4486fe786296ee096abfba9206f19bd8f30284978cd0dd1126b0c6a6d3`) contained both borrowed and owned `media_export_link` declarations. The g1-m08 and g1-m22 files observed were older and contained neither declaration. The current ArtifactEditor declaration uses the borrowed `Result<Option<&str>, ValueError>` contract; the docs renderer invokes the ArtifactApp hook. Removed the conflicting owned declaration and forwarded the borrowed hook from EditorApp to ArtifactEditor.

Focused source admission passed for unique declarations, borrowed result, forwarding, and renderer call. The repo limits check could not be admitted under critical host memory pressure and was cancelled. No native build was started. Published parent custody comparison remains with the coordinating agent.

## Energy and linked-input audit

Energy registers image, embedded EPW and native snapshot Pack export factories. Its image and EPW producers read the selected original snapshot; the editor does not implement `media_export_link` and its producers do not consume `linked_input_pack`. No generic linked consumer was established for these outputs. The renderer pins source, port, checkpoint and window identities, window stamp and variant before advancing. Linked input checks cancellation before progress, bounds the reply Pack, drains the owned receipt, and retires a retained Pack. Its restored native companion covers refusal, zero-copy handoff and sibling cancellation isolation; this audit did not execute that native test. No independent production defect was established.

The test-inclusive source preflight passed at 261,995 / 262,144 bytes (11 files, 3,661 lines; run `20270101T142742599Z-96605-vxbf6i`). Concise trait documentation and a single-line forwarding method restored admission after concurrent source growth. The broader library-only OS scan had unrelated failures in renderer, host, and unresolved modules.
