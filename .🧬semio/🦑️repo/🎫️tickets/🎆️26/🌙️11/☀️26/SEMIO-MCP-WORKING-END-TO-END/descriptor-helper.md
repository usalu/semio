# Descriptor Helper

`describe-component.py COMPONENT wfc` (or `note`) invokes the installed prototype emitter with `describe COMPONENT --out <new-directory> --prepare-actor`. Its output is under `🗑️generated/described/<name>`, and an existing destination is rejected. The helper requires nonempty pack and JSON object, and checks the actor image magic, minimum header length and component SHA-256 identity. The emitter executes the component's genuine `describe` and validates descriptor identities and declared codec ownership. Header and digest checks do not prove that the actor image fully restores; that requires the runtime's restore validation.

The emitter's `capabilities` command returned `{"version":1,"prepareActor":true}`. The helper's `--help`, root discovery and emitter path were checked. As of preparation, the WFC and Note WASM components have not linked, so no descriptor or prepared image has yet been generated or validated.

The staging helper streams SHA-256 through the Python standard library. The [staging regression](test-component-staging.py) reproduced a failure on the host's Python 3.9 before the change and passed afterwards. It checks the digest and byte length of a synthetic prepared image and the exact installed component bytes. Actual Wasm and native runtime validation use the component build and model session.
