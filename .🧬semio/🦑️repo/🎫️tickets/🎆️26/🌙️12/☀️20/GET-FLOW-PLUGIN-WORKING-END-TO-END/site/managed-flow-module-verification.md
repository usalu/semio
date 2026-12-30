# Managed Flow browser modules

Run after the managed release build, with the absolute retained source root used by that build:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/verify-flow-browser-modules.ts' /absolute/path/to/retained/source
```

An optional second absolute argument chooses the managed modules root; the default is `.cache/b/p/m/browser/release/modules`. The caller must supply the actual held source cut; the script does not prove that the path is immutable. It derives owners, deployment names and component base names from the cut's Cargo manifests and checks the ten Flow roster identities. It admits the canonical component receipt and source capture with their existing owners, verifies every recorded source observation against the supplied cut, checks the descriptor digest and identity, admits the existing transpile receipt and its stage bindings, and checks indexed files and selected core byte hashes. It emits one JSON result per identity and exits nonzero for any invalid or missing output.

The bridge is verified as a regular indexed file; its bytes are not bound by the component receipt. The raw linked component is not retained in this managed module and its bytes are not independently rehashed. The transpile receipt is internal build evidence, not a signature. This verifies pre-Vite managed outputs; the separate candidate verifier checks the final staged publication.

Evidence:

- Held source `ee8943532085` yielded ten authored identities; the current release modules were absent, with ten actionable errors and exit 1 (run `20261228T083558848Z-8655-oiwm1n`).
- Existing prototype modules were rejected as non-release and absent entries reported individually (run `20261228T083718100Z-12933-36ipbf`).
- The real existing prototype BIM receipt and canonical source capture successfully passed the shared parsers and digest binding (13,197 rows; run `20261228T083731497Z-13653-kbcgyd`). This is not a release-output positive.
- Existing transpile receipt tests passed 4/4 including an independent schema validator (run `20261228T083723660Z-13263-schjv8`).

No full managed Flow release is available yet for a positive end-to-end run. Run the command again with the actual captured source root once the managed builder has finished.
