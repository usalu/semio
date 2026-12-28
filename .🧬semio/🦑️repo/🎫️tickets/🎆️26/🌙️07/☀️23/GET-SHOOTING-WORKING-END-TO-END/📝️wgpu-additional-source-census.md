# Additional WGPU source census

Live source census `20261227T065121810Z-88588-zm7rgx` confirmed authored import sites, and `20261227T065136102Z-90015-oksog1` confirmed all five paths absent.

Authenticated peer reads g1-m10 `20261227T065148113Z-91179-dbjzdv`, g1-m11 `20261227T065148104Z-91178-58i61a`, and g1-m03 `20261227T065148102Z-91180-zafkgx` matched on the following files. Full payload hashes and lengths were rechecked before create-exclusive writes (`20261227T065859563Z-39531-olfxef`):

- `🎞️frame-worker/plugin-reload.cases.json`, 1,168 bytes, SHA-256 `51a198d7470bfb927f77d972b9d3b19f2eb02639c83351713221c8bf4cfe4cb8`.
- `🚀️browser-boot/🎫️issued-scope/🟦️.ts`, 2,860 bytes, SHA-256 `c98e307b39745cd2a8cc31de14adefbdfb2491c0e89d2f09c440a3f612b9ea3d`.

The browser issued-scope module imports successfully in Bun (`20261227T065911613Z-40861-1hstd0`); the JSON fixture parses. No product build was run.

Three source paths remain unresolved and were not written:

- `🎞️frame-worker/manual-suppression.ts`: m10/m03 agree on SHA-256 `d8b3c621ce1da851a9d59a0320d181dee82fd83c54353098ad007c8f33cc4221` but m11 reports a different revision `b49760dd75eaeb827ab7740037143ce37723c78bbf938462649ce41ebab0fe0b`. This conflict needs authoritative current-source identification.
- `🎞️frame-worker/🔗️linked-artifacts/🟦️.ts`: only m22 returned a file, hash `6a124ba24a2350de9ab94ef71516e33b2ff88069ddcb9e236cf7e6feddddad20`; m10, m11 and m21 report missing and m03 refused.
- `🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts`: only m03 returned a file, hash `30131bef16555dd6779da9d7bdd27e89eb427fffc7b23196f1f8625c95e0a46e`; m10, m11, m21 and m22 report missing.

Additional peer read runs: g1-m22 `20261227T065235905Z-96677-89yy8m`, g1-m21 `20261227T065235905Z-96678-qlqusy`. No single-source or disputed bytes were installed.
