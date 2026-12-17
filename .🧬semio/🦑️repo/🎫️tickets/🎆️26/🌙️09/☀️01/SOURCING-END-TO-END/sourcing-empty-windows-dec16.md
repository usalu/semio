# Sourcing Empty Window Investigation

The clean focused browser capture reached `ready:sourcing` and showed four window chrome panels with Actions and Utilities but no app body, stock rows, canvas, console fault, or failed request. The captured readiness is not proof that the actor mounted or published a UI tree; actor and patch receipts remain outstanding.

The Sourcing editor explicitly declares `reference_birth` as `default_document`, which validates and parses the authored demo stock DSL. The generic mounted instance constructor obtains that producer before creating the document envelope and store; a missing producer returns an `app.reference-birth.missing` fault. This describes the source path, not proof it executed in this browser session.

The window definitions use the same body-key constants as the Sourcing render router. Its preview native test expects the empty-selection label even with no selection, and its pool native test expects a surface. Therefore an empty stock collection alone cannot account for all four blank bodies. The router has an empty-text fallback for an unknown body key, but there is no evidence the browser passed an unknown key. The bounded render path can defer and carries failures through staged lifecycle handling; no captured receipt yet establishes whether render was requested, completed, or published. Inspect actor lifecycle and UI patch/ingress evidence before attributing the blank state to a native failure or changing code.

Sourcing does not override `uses_render_work`, whose editor default is false: the staged render-work request admission route is not used by these bodies. Its `render_with_request_context` directly returns the assembled tree or an assembly error, while framework lifecycle and publication may still defer.
