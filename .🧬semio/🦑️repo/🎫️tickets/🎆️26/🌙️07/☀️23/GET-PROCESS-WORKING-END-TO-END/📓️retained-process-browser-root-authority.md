# Retained Process browser root authority

The Process stage loads the two-human helper and relative witness modules from the retained session's `sourceRoot`, then passes that immutable root as the helper's `repoRoot`. Browser preparation requires the checkout authorized by the native caller, while acceptance records and the dev-serve log also use `repoRoot`. The snapshot therefore cannot serve all of these roles.

The retained child entry validates its parent, nonce, workspace, overlay, and overlay receipt before starting the stage. That entry does not currently transfer a scoped overlay authority to the stage. The stage must not derive execution authority merely from `process.cwd()` or an arbitrary path.

Changing only the stage argument to the original workspace would cause the strict-joined serve to spawn the live workspace renderer and cause relative witnesses to load from the live workspace. `ensureDevServe` deliberately refuses occupied ports in strict-joined mode, spawns its own child, and checks its nonce receipt for Hub, variant, renderer, and profile; this receipt does not bind a source digest. Prestarting a retained renderer is therefore not a supported fix. Absolute retained witness paths alone cannot repair renderer provenance.

The earliest complete seam is a nonce-validated, scoped overlay authority handed from the retained child to the stage, followed by a held-source two-human helper contract that separately uses: the authenticated original workspace for browser preparation and acceptance records; the authorized overlay for renderer execution; the retained snapshot for witness imports; and a writable external location for logs and reports. Renderer startup must remain under the overlay's custody for the entire strict-joined child lifetime. The stage must reject an older helper contract and artifacts inside the held snapshot. This requires source changes to the helper and child authority, so an already sealed source cut containing the old helper cannot acquire this behavior merely by changing the live stage.

No browser, Hub, build, or renderer was launched for this diagnosis. No production source was changed while the overlay authority and sealed-helper constraint remain unresolved.

## Split-root implementation

The retained child now lends scoped, authenticated source and overlay custody. The held-source browser helper checks that custody and the native Original workspace, validates physical root separation, resolves witnesses within the held source, runs the serve fixture from the held overlay, and keeps serve logs and reports in the external artifact directory. Browser preparation and acceptance records use the original workspace. Generic callers retain their existing root behavior. The stage requires custody, checks the held digest and source, and refuses artifact roots inside the source.

The ordinary strict-joined serve receipt still does not prove which source or products the renderer consumed. The Process stage therefore requires an explicit source-bound renderer proof contract before creating its matrix directory or starting its Hub. The current helper does not claim that contract. Renderer transport and proof are being developed separately; this guard must only be satisfied once that proof is enforced before case acceptance. A fresh source cut is required to include the new helper and custody code.

Focused pinned-Bun validation passed 11 tests and 99 assertions across the stage, retained root and child custody suites. These exercise root separation, witness containment, original workspace selection, serve-root routing, revoked custody, cross-copy signal descendants, and refusal without renderer proof. No browser, Hub, renderer, managed build, or volume was started.

A direct pinned-Bun import of the actual stage and helper also confirmed the missing renderer proof is refused. The existing retained-cold playground route carries a held cut and prepared component and activation proofs to Vite; generic `repo run` with an overlay working directory does not establish those product identities. Connecting the `s` renderer to an authorized retained-cold route remains the separate producer task.

## Joined retained renderer integration

The Process stage now enters the actual scoped matrix renderer transport inside the retained Hub callback. The projected prototype child opens the source-bound retained browser successor, which checks the same listener's joined Hub challenge before it reports readiness. The stage takes its port and source digest from that authenticated ready frame, runs all eight cases inside the one supervised session, and constructs evidence only after the transport has received a clean child terminal. The helper uses this already-open origin directly and never calls the generic serve fixture for retained cases. Renderer cancellation is combined with the issued Hub control signal and checked between cases and before acceptance records.

The earlier missing-proof guard was replaced by the real transport call and a held-helper contract requiring support for an already joined listener; the helper marker alone is not treated as source proof. The generic two-human caller retains its original serve behavior. A fresh authenticated source cut must include the child transport, the joined successor, the stage and the helper.

Combined pinned-Bun stage, helper, transport, joined-receipt and retained-session suites passed 13 tests and 176 assertions. The owned-child failure and cancellation fixtures emitted `SIGKILL ... send-failed` notices while joining their own test children, but reported success. No actual Hub, renderer or browser was launched; the full joined end-to-end execution remains unverified.
