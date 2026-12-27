# Native renderer generation recovery

The WGPU native entrypoint imported `📦️modules/🎫️generation/🟦️.ts`, absent from the local tree and HEAD. Its Rust host receiver was also absent. The previous renderer ticket `26/07/23/GET-SHOOTING-WORKING-END-TO-END/native-generation-gap.md` identifies the authenticated generation authority as authored source on fleet peer g1-m11, not a local generator, and documents an earlier replica recovery.

The fleet mesh listing and read returned the broker, Rust receiver, two channel/offer schemas, channel encoder, broker test and test fixture. All seven paths were absent locally immediately before recovery. The peer bytes matched their reported SHA-256 and length, and a second peer read gave the same seven digests. The TypeScript relative imports resolved against the live tree or recovered batch. Files were created with exclusive create, with the imported broker installed last; no existing path was overwritten. Post-write SHA-256 checks matched all seven peer files.

The restored broker test passed using `repo tools exec --light bun -- test ./<generation test>` (1 pass, 599 assertions; run 20261226T232007423Z-50176-2mdk83). This validates the authored test, not the entire native renderer build or immutable snapshot promotion; active builds were not restarted.
