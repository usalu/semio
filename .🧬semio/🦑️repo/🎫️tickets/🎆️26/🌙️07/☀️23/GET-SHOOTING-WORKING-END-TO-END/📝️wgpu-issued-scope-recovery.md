# WGPU issued scope source recovery

The selected owner run `20261227T063111633Z-39960-zmfnlf` failed graph admission for the absent `🌐️server/🎫️issued-scope/🟦️.ts` under the WGPU renderer. Live inspection `20261227T063459295Z-47820-jxmlg7` confirmed that the server script imports its three scope APIs at line 20 and the file was absent. Three retained checkout directories did not contain it (`20261227T063512954Z-48326-x3lkkw`).

Authenticated fleet reads from g1-m10 (`20261227T063553252Z-49560-4vsqra`) and g1-m03 (`20261227T063621571Z-50628-pxn1ib`) returned identical 7,304-byte contents, SHA-256 `66291905d63ee5b1254d97225a4c734853da95edd29fb41470a4227d2d3bd824`. Both payloads and their declared paths, lengths, and hashes were verified before a create-exclusive write (`20261227T063751925Z-53684-ohfcrm`), so no existing live file was replaced.

The server import now advances to a distinct missing dependency, `🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts`; consequently the full import is not yet verified (`20261227T063800305Z-53994-lh9cgi`). No product build or Git mutation was performed. The fleet read launcher independently announced automatic background tool promotion, which was not controlled or stopped by this investigation.

The subsequent scoped-proxy path was also absent live (`20261227T063827429Z-54767-wo6v69`). Authenticated g1-m10 and g1-m03 returned matching 10,484-byte content, SHA-256 `4a2c410fd896fb74a881490871f971797a6e2b43f4310cbea69421805d711ea3` (runs `20261227T063834047Z-54924-vo8op9`, `20261227T063834047Z-54925-jc7qml`); both full payloads were verified and the file was created exclusively (`20261227T063907878Z-55947-65t0tu`).

The next server import attempt (`20261227T063915289Z-56463-2xj3oj`) advances further but finds another missing file, `🌐️browser-host/📇️hub-discovery/🟦️.ts`, imported by issued-scope. Full server import remains unverified.

Further server closure recovery used authenticated, matching g1-m10 and g1-m11 bytes and exclusive writes:

- `🌐️browser-host/📇️hub-discovery/🟦️.ts`: 11,554 bytes, SHA-256 `c7d47e1e6f080f8c7f5386b1c7deb109ba8b35b13111fbd64494e54d8952a188`, read runs `20261227T063942639Z-57699-fuzixw` and `20261227T064024061Z-59076-8yz4zv`, create run `20261227T064053439Z-59854-52ldmc`.
- `🌐️server/🎫️issued-scope/🧬️schema/🔣️.json`: 757 bytes, SHA-256 `72f112b6e626e03ab9146bfd193c697f93dc31886757b9dce0ec124b74855e47`, runs `20261227T064111296Z-60345-76y7v0`, `20261227T064111290Z-60344-ar0zzk`, create `20261227T064135118Z-61014-19gj21`.
- `🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🧬️schema/🔣️.json`: 935 bytes, SHA-256 `d158e7630cd008501af8fdb0b2ca2a523c242450a641703e541e92681523993f`, runs `20261227T064148545Z-61439-tuv7rw`, `20261227T064148418Z-61438-0nwd0f`, create `20261227T064216259Z-62493-tene00`.
- `🌐️browser-host/📇️hub-discovery/🧬️schema/🔣️.json`: 6,409 bytes, SHA-256 `d2a9eb3c762b263d47b9b8e04ebb9e6670f1d6eb2adb508c9c6651a1ebb4c9d4`, runs `20261227T064229269Z-62825-cchbds`, `20261227T064229266Z-62826-q84s8g`, create `20261227T064248043Z-63482-vn44cl`.

Final server import `20261227T064253766Z-63646-056guj` reaches an existing-file API mismatch: `readReceivedCutScopedPluginRosterV1` is absent from the live registry session live-catalog reader. No existing source was overwritten. Full server import remains unverified at this boundary.

The current registry/WGPU source search `20261227T064352248Z-65718-ly5ulk` shows that the live catalog reader exposes `readScopedPluginRosterV1` and `readCutScopedPluginRosterV1`; neither has the received-cut signature. The underlying session reader separately exports `readReceivedCutPlaygroundSessionV1(invocation, variant, cut, phase, signal)`, but the live catalog has no corresponding roster projection. WGPU issued-scope is the only registry/WGPU reference to `readReceivedCutScopedPluginRosterV1`. Substituting the other roster reader would change custody; the existing file was left untouched.

The received-cut scoped roster composition subsequently landed concurrently in the existing live catalog reader. It invokes `readReceivedCutPlaygroundSessionV1` with its exact arguments, then projects using the invocation's native Original build mode and existing roster projector. It does not use either retained or parent-cut reader.

A neutral JSON fixture and focused tests were added beside the reader. Combined test run `20261227T064716425Z-74087-3sybvn` passed two tests and five assertions: a mocked received reader verifies exact authority forwarding, projection shape against Ajv, independently calculated sorted expected rows and SHA-256, and propagation of refusal; the real reader separately refuses a fabricated invocation and cut. The positive test does not establish a successful real leased read. The live WGPU server import now passes (`20261227T064724605Z-74257-4gkbv6`), without a product build.
