# 🎈 The MCP server lets go of `products` (design, 28 December, 20:55; no code yet)

**Why.** Five servers of living AI sessions on g1-m20 hold `.cache/b/p` for 4.6 to 18.4 hours (measured by lean-builds); while one session is open the image gives nothing back. `mcp-light-front-stage` does not change that: its front keeps the claims on models and image.

**What holds it (read).** `🌉️mcp/📡️stdio/📦️component-models/🟦️.ts`, `withMcpComponentEnvironmentV1`: the body, which lasts as long as the server, runs inside `withRepositoryCacheStoreV1(…, "products")` and `withRepositoryArtifactGroupV1`.

**What allows the change (read).**
- The Rust server takes any absolute model root of at most 224 characters whose parent ends with `browser/<mode>/<directory>/<24 hex of the crate path>` and whose name is the generation (`🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:146-156`). No new native binary.
- The look every 15 s keeps the last stamp when a model head cannot be read (`🌉️mcp/🟦️.ts`, `observed`), so a detached image disturbs no running server; a new model is seen once the image is attached again.
- The generation names receipt, sources, contract, binding and the digest of the prepared image, so it can be the name of a shared copy.

**Shape.**
1. Inside the group, after a model is verified: a private copy below one folder per user and machine, `<root>/browser/<mode>/<directory>/<key>/<generation>`, written beside its place, checked file by file against the digests of the receipt, then renamed. Shared by all sessions of the machine: a prepared image may be 512 MB, a copy per session would cost more than the image gives back.
2. Then the group and the store end; the body runs outside them with the control of the phase.
3. Owners: one claim file per process and generation (`ownProcessIdentityV1`, as in `📦️binary/🧹️temporary`). A generation without a living claim is removed by the next start and by the end of the last owner; a claim that cannot be read counts as living.
4. Taking and removing are serialised by the lease module, never by looking first.
5. No room for the copy (host disk below its floor plus the copy): keep today's way, with one line that says so.
6. The copies are an area of the ledger with a bound, so they do not become the next unseen consumer.

**Proof.** Vectors: two sessions share one copy; a session that dies leaves it to the next; removal while another takes it; a copy cut off in the middle; a changed byte; no room; a model published again is taken. The image must be free (maintenance acquired) while a server serves. No real image, no build.

**Gain, inferred.** Only what the images can give back beyond the copies. To be measured on one worker with the main session's word: size of the models a server uses against the free space inside `products`.
