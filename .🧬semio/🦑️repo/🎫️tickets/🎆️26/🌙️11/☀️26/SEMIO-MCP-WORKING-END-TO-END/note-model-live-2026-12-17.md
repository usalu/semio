# Fresh Note model through Semio MCP

The local fallback compiled the current Note component for WASI in 31 minutes. The native describer executed the 115 MiB Wasm and produced a matching descriptor and a 22,668,642-byte prepared actor. The staging helper checked the descriptor owner, nonempty descriptor pack and actor header against the component SHA-256 before granting the exact pair to the ticket-local gateway.

The [actions flow](model-session.py) passed 17 requests. The live gateway created the Note artifact, identified the authored `addBlock` capability, prepared and invoked it, and verified the expected revisions and snapshots through undo and redo. The first prepare took 145.39 seconds and invoke took 6.56 seconds. Subsequent prepares took 26.89 to 34.01 seconds. Undo took 2.95 seconds and redo took 4.19 seconds. These timings use the unoptimized native test executable with the actual prepared Note actor. A longer native sample spent most of its recorded active stack time in guest execution and output decoding. It does not isolate a cause for the end-to-end delay.

The independent export regression passed both requests. `artifact_export` returned a 727-byte document payload inside the untrusted envelope in 102.61 seconds.

The official MCP SDK independently created, opened, validated and snapshotted a different Note artifact through the same staged actor. A second gateway process reopened the workspace and returned the same snapshot content.

The authenticated HTTP transport also created a Note artifact and returned a nonempty pack and SPR in its untrusted snapshot envelope. The HTTP probe verified a 401 for a request without the credential before exercising discovery and the artifact calls.

The 15-request transaction flow passed. It prepared two edits, rolled back their transaction and verified that the pack and SPR matched the original bytes. It then committed a separate transaction and verified that the resulting content differed from the original.

The framework flow passed six requests, including preparing and invoking `framework.createAlternative` and cancelling a second prepared framework action. A second Note export flow passed both requests. The four flows completed 40 requests in total.

The capacity warden terminated the BIM build before linking. Its warm WASI directory remains available for the retry. This Note run uses the explicit ticket-local executable and model manifest. It does not repair the configured launcher's managed cache or establish live execution for the other plugins.
