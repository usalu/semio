# Stdio Runtime Host Audit

The four investigated candidates are potential size reductions, but no per-artifact wasm function counts were measured, so their size ranking and the effect on the 1,000,000 function limit are unverified.

| Artifact | Authored composition relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/` | Existing app owner | Native factory count |
| --- | --- | --- | --- |
| glTF | `🧊️gltf/🧩️composition/🔣️.json` | `stdio-mesh` | 1 |
| DWG | `🖊️dwg/🧩️composition/🔣️.json` | `stdio-cad` | 1 |
| STEP | `📐️step/🧩️composition/🔣️.json` | `stdio-cad` | 1 |
| PDF | `📖️pdf/🧩️composition/🔣️.json` | `stdio-pdf` | 2 |

All four have `catalogPackage: null`. The composition contract at `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/📋️contract/🟦️.ts:60` requires a catalog package, zero native factories, and all apps owned by the runtime host. They therefore cannot be moved by adding `runtimeHost` alone. Native factories must remain available with exact owner, schema and capability bindings; simply dropping them changes the native openable catalog. The published factory roster is `🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog/📜️native-codec-factories.json`. The exact provider closure test is `🌎️hub/🗿️artifact-authority/📇️native-openable-provider/🧪️tests/🔬️unit/🦀️.rs`. The runtime host generation test hardcodes exactly IFC and semio in `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🧪️tests/🏠️runtime-host/🟦️.ts:12`; catalog and shipped-fleet tests validate host ownership and exact catalog topics.

Trusted catalog startup reads and verifies the selected packages and descriptors, previews native providers, and registers guest components in `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🦀️.rs`; this is not zero loading at startup. Guest wasm compilation is demand-driven when unresolved rows require a component, as evidenced by `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🔬️unit/🛡️loader-trust-laws/🦀️.rs:414` and `🗜️guest-codec/🦀️.rs`. The loader tracks selected hosted codec targets and natively bound identities, so any hosting change must preserve exact native bindings and profile closure. Activation descriptors alone do not prove every startup mode loads hosts only on demand.

No builds or tests were run in this audit.
