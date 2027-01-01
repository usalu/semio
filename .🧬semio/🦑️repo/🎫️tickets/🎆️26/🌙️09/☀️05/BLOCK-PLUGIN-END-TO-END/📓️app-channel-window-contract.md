# Align browser and native media submission

The shared version pin, Rust codec, native save and playback callers,
window-scoped handler and cross-language vectors use app-channel v29.
A partially synchronized TypeScript change advertised v30 and appended
window fields to SubmitMediaExport. The existing browser caller already
qualified the port with the canonical window identity and generation,
which is how the native dispatcher resolves scope. The extra fields and
second version gate prevented signed Block import and preview receipts
from being admitted.

The browser wire type and codec now match the authenticated m21
counterparts and the existing shared Rust vectors. The media command
uses the same qualified port carried by the renderer and native Bridge.
The signed browser action validator takes its version from the shared
TypeScript app-channel constant. The v29 schema and Rust version are
already pinned and the production window generation checks still apply.

The exact diff in run 20270101T121608348Z-27261-e4uoa7 isolated the unintended
suffix from unrelated work. The two missing neutral scope fixture files
were recovered from the authenticated peer after proving both of their
callers match local bytes in 20270101T121848595Z-30440-29an25. Their SHA-256
values are 5f491fa5bce65a0ff520d7b0a2ca8f8a577af6fa5afb06feb1176fc6a8d0cc4a
and 4f35009a742058240820fad1dffda8634874ce6f791ddb8d7eb2a62beae3adf3.

The app-channel and document adapter selection passed 98 cases in
20270101T121904406Z-30681-chyg1w, including shared Rust neutral bytes and
the independent LEB128 reference. All 115 signed-import and browser
regressions passed in 20270101T121813004Z-29715-frbay6. The focused WGPU
browser media scoped-playback case passed under its Vitest suite in
20270101T121957671Z-31657-0l4b7t. These are current-source checks. A fresh
mounted Pages candidate has not yet been produced.

The registered full WGPU browser media test is live as
20270101T122017843Z-31998-ppfout and is queued for its 768 MB host grant.
The release catalog step still waits for 1792 MB and the exact native
renderer retry is queued for 6549 MB. Managed admission reports host
swap pressure for all three. No additional compiler was started.
