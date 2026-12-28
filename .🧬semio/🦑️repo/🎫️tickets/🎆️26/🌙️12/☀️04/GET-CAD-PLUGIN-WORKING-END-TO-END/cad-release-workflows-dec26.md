# Packed CAD release workflow qualification

[The release workflow runner](cad-release-workflows-dec26.mjs) accepts a packed public-equivalent stage and its exact release ID. It uses one fresh desktop Chrome context and an ephemeral read-only loopback host. The procedure starts from the actual CAD editor route and makes a small visible edit through the normal Shape command search and two hit-tested viewport clicks. It then waits for **Saved in this browser**, reads the selected document ID from the public saved-document list, starts a clean document, and reopens the exact saved row. Starting the clean document must remove the first Line from view before reopening the saved copy. In the reopened document the runner draws and saves a second Line. Reload must restore that same row and the complete Shape snapshot, including both Lines' IDs, geometry fingerprints and placements.

The newer renderer still exposes scoped window search and stable shell markers. The runner uses `data-semio-browser-documents="saved"`, the stable `new`, `list`, and `open` controls, and `data-semio-browser-document` with `aria-current="true"`. Selecting a saved row and starting a new document each reload the page internally. The test arms the navigation event before the action, waits on drawing and document state, and reads the scene in one DOM evaluation so a detached viewport during reload does not cause a stale lookup error. The older `import-reopen-run.mjs` measures counts and catches errors without guaranteeing a nonzero exit. `accept.mjs` remains appropriate for the broader preview/import/download/large-document suite, and `cad-native-handover-dec26.mjs` remains the separate same-origin upgrade test.

Static admission checks match the stage's root release, application-owned document storage, the declared entry and the CAD core's part sizes and SHA-256 addresses. `--core-sha256` checks the manifest against the intended linked guest, which matters for renderer-only diagnostic cuts. In browser mode the read-only server independently verifies actual successful GETs for the entry and each packed CAD core part, including requests made by the boot loader. The harness records HTTP and request failures, page errors, Chrome crashes and guest traps with workflow phases. It distinguishes canceled requests during an intentional navigation. Any unexpected network or runtime error fails the gate. The browser case has a 145-second deadline and closes its isolated context and server.

## Lightweight verification

| Stage | Release | Index SHA-256 | Static result |
| --- | --- | --- | --- |
| `~/.sbc/r3dec26-qual` | `0c8fd3e76379` | `e5e5dc1f5ed01461c1df3851040dd4dbfbe7bafef4f970bf111f0f8580912d58` | One entry and three CAD parts verified (`20261226T181645158Z-24471-1bac9d`). |
| `~/.sbc/r4dec26-renderer-qual` | `777af0aedc7b` | `49c3ab863fec7dfe61cefa93dc1ece92eecb6356c2731022819a0969b451f0f3` | One entry and three CAD parts verified, manifest `acff9a75bfdef4c01c46d8b459914e29d2225defb736add8be990c8d2da69b92` (`20261226T181741831Z-27399-8nobli`). |

The r4 renderer diagnostic currently carries the earlier guest with core SHA-256 `eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02`. The newer native guest needs a separately packed and identified stage. The exact browser result for the earlier guest is recorded below.

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2000 --cpu=2 -- \
  repo tools exec --light bun -- "<ticket>/cad-release-workflows-dec26.mjs" \
  "$HOME/.sbc/r4dec26-renderer-qual" 777af0aedc7b \
  --core-sha256=eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02
```

Append `--static-only` to run the asset preflight without a server or browser. For final release qualification, use the final packed stage, release ID and independently recorded new guest hash.

## Earlier guest and newer renderer browser result

Run `20261226T181824749Z-29120-qhkqv2` served `777af0aedc7b` on read-only loopback port 62430. All four expected entry/core asset GETs succeeded. Shape loaded 15 starter objects. Drawing and saving Line 16 produced document `01a2b393-60d0-78cd-b6b7-34f523a8274f`, Line `object-01a2b393-72e1-7aa6-97d2-2fa753f6784c` and geometry fingerprint `005ea28cd0df2840.196`. Starting the clean document removed that Line. Reopening its exact row restored the 16 matching objects. The final reload passed exact object and active-row assertions before the network/runtime gate failed. The earlier runner only recorded the reload checkpoint after its strict gate. The updated runner records that checkpoint first.

The run reported one native failure for actor `cad#1` during the previously combined New and reopen phase. The trace has no timestamps or subphase information to determine which transition emitted the refusal. The original turn reported `UnsupportedOwner: Window owner must declare its original native Pack receiver`. The shard then marked the actor terminal. Worker fault mirrors, three disposed tree refreshes and `actor-poll.terminal` all refer to that same actor. A separate boot request returned 404 for the release's `🧾️packed.json`. Both fault sets are release blockers. The earlier run closed Chrome and its server.

The updated witness splits New and saved-row reopen, records cold core, entry, paint and stable-scene measurements, and now sends a fresh mutation to the reopened document before reloading. The final gate reports both network and runtime errors. Node syntax and the exact older asset-only preflight passed in runs `20261226T182621340Z-54286-6eo815` and `20261226T182621570Z-54280-qgshmr`. The updated browser sequence awaits the repaired guest.

## Native window config repair

The window config loader reaches `WindowConfigOwner::native_pair_demands` when opening a saved original Pack/SPR pair. The previous CAD macro implemented window birth and bounded publication, and inherited the default pair refusal. The loader also requires its operation decoder to replay the stored window configuration history. The shared CAD owner now declares the existing bounded Pack/SPR pair admission and canonical typed operation receiving. Shape, Building, Energy, and Structure Classic all instantiate that owner. Window config, view, sun, dislocate options, camera, projection, and the Set mutation now expose the applicable native receiver contracts. The state still uses the `cad.worldwindowconfig` envelope and existing field identities, and its mutations retain the same canonical wire.

The frozen guest needs these three updated files, relative to the CAD `✳️any` subset. All dependencies were already present in the Cargo manifests.

| Source | SHA-256 |
| --- | --- |
| `✏️editor/🎭️modes/✏️edit/🪟️windows/🎚️config/🦀️.rs` | `885680506a6a9e24d56317580c0699f90b1bddbab792a0bcc46e49e3058d17d3` |
| `✏️editor/🎚️config/🦀️.rs` | `0cdd262749b59150d223f3a43459a9e0beb3d2983a53e5c483d6e8aa7aead81e` |
| `🧬️schema/📸️snapshot/🦀️.rs` | `0cd687ed62da65f81bd8d0f477c8ef8ca05c4f15df9ae686f2fcc62e51ba394d` |

The existing neutral window fixture now specifies all four owners, their 32 KiB header quote ceiling, and a patched camera up vector, nonempty view lists and active plane. Ajv validated the independently patched result from fast-json-patch against the CAD schema, and the TypeScript parser matched it exactly in `20261226T182333124Z-43880-ehym02`. A separate source check confirmed each owner invokes the shared macro and its declared kind equals the fixture in `20261226T182634120Z-54830-kyhym8`. The focused Rust test checks all four bounded pair and saved operation declarations. The existing native app law in the same suite exercises window ownership and exact Pack/SPR scene replay. Run both with `repo tools exec cargo -- test -p semio-s-artifact-cad-cad-modes --test cad_modes_window_config` on the next available guarded Rust lane. Neither Rust test was executed here while the exact guest build held capacity. Installed Rust toolchains had no usable rustfmt.

## Route-repaired renderer with the previous native guest

Run `20261226T182624709Z-54387-hux0b3` on diagnostic release `305d2887ceb9` had zero network failures and confirmed that New starts a clean 15-object document. The original saved row reopened with 16 exact objects. A fresh Line command then grew that row to 17 exact objects and reached the saved state. Native window receiver faults were independently observed on reopening and reloading, with none during New. Both actors retired after their refusal. The reload reached the exact 17-object comparison before a visible unloaded-documents alert intercepted the Saved documents button, preventing the final row confirmation.

The reload emitted two additional `plugin.document-load.members-differ` read-back errors for the saved document after the window receiver refusal. The original operation is distinct. The Rust [archive merge](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🗃️archive-merge/🦀️.rs) compares the complete live owned-member entries to the archived members in reverse receive order before touching root history. A member entry includes the owner, reference, ordinal, and serialized member envelope, so the error alone does not distinguish an absent child from order or changed member bytes. The two faults did not log these inventories.

The AppChannel merge driver returns `unmergeable` for this code from an acknowledged terminal status. Direct command refusals reject instead. The shell's `FolderReadBackRouteV1` catches rejected merges, suspends writes and detaches the folder, accounting for the visible alert. An ordinary unmergeable result can fall back to load after initial adoption, whereas a preloaded or edited session with unread folder state detaches to preserve its live edits. The browser error is compatible with a rejected merge rather than this ordinary fallback. The prior script did not record reply frame classes, so it cannot identify the command stage or show that the underlying inventory would still differ with a healthy actor. Repeat the strict two-edit run against the repaired guest. If the code recurs independently, capture the replied frame/phase and the live/archived member identities and envelope hashes before changing merge or folder policy.

## Projection default found by the WASI compiler

The exact managed guest compile `20261226T185550137Z-32623-pqtvs7` reached the CAD model and refused the new `CadCamera` native derive because its nested `CadProjectionDsl` default had no `NativeDefault` implementation. The model now uses the framework's `NativeDefaultValueCursor` for the whole omitted projection. That field has seven authored short labels totaling 40 UTF-8 bytes. The native producer quotes copy, allocation capacity, and potential release before reserving any string. It records the actual allocation marker and returns the paid receipt. An unsuccessful allocation reports and drops the already-reserved partial labels. The ordinary and native defaults use the same labels and field initializer.

Source verification `20261226T194037656Z-42879-oo73sz` matched all seven literals to the neutral schema fixture and checked each newly derived record. `CadCamera.up` uses the framework's empty Option default and the active plane uses its empty String default. The camera position, target, zoom and FOV have explicit cold-default functions and remain required in canonical native operation payloads. Complete projection fields are also part of the authored JSON schema. The repair preserves the meaning of omitting the complete projection.

The neutral fixture adds a 40-byte projection label budget. The focused Rust suite checks the original quote and the ordinary omitted projection's exact authored values. Ajv, the independent JSON patch library, and UTF-8 byte counting passed in `20261226T194024824Z-42457-pzfsne`. The repaired WASI artifact and native test suite still need the managed warm lane.

## Optional Window Pack camera qualification

Add `--window-camera` to the packed workflow runner when the guest's window settings need their own assertion. After New, reopen the saved document and commit the second Line as usual. The opt-in then activates **Top View** or **Draufsicht** from the Shape pane’s public Actions catalogue. It requires the updated guest camera to be orthographic and above the target on its +Z axis. It also checks the synthetic document's `semio-window-configs/configs` entry using a read-only transaction and waits for the same Shape window's nonempty Pack digest to change. The final plain reload must match the complete guest camera from `data-camera-json`, the exact scene objects, and the same active document row. The network and actor gates still apply.

The default smoke omits this extra command and its storage probe. Both flags may be passed with `--static-only` for asset validation without a server or browser. The opt-in runner hash is `ff169205d45532ca5e304ec560ccf4121805b424616f8571e5963e30ef636c88`. Node syntax check `20261226T205151995Z-16926-qrq3dh` and 305d static asset preflight `20261226T205152129Z-16899-uakk1x` passed. A packed browser run is pending.


## rc5 kept window operation wire and camera gate

Browser run `20261226T215435644Z-67066-wphajw` against `ac92b58a8a56` passed save, New, reopen, and another Line. The camera witness timed out while the Shape camera retained its initial perspective pose. The same run observed `original JSON operation wire header differs` while reopening stored CAD Shape, Building, and Structure Classic settings during the plane and layer witnesses. The shell's kept-window shelf copies the guest's complete paired envelope to IndexedDB and returns the same bytes. It drops an entry after a refused load.

The CAD window owner's `OpBinary::encode_op` writes ordinal record Pack, and the window's `.spr` stores those bytes for every authored operation. The old load registered a canonical JSON receiver that demanded `b"op"`. Replaying an edited window therefore refused before receiving the mutation. The CAD owner now uses the existing ordinal record receiver and matching borrowed ordinal publisher, with the owned receiving derives for the aggregate and its Set payload. The configured format and ordinal remain `1, 0`. The receiver retains the same bounded original source and applies to all four window kinds. The production source SHA-256 is `9b5853a5fbd714f3a2e23228cb2021197842e4ee41b8e2d7c5817e7b6941c630`.

The native ownership law now requires that the edited Shape `.spr` actually contain binary operations and checks their exact `OpBinary` round trip before feeding the original envelope to a fresh mounted app. The neutral fixture supplies the ordinal prefix, and the standalone codec law checks the installed publisher selects that ordinal. Python `struct` verified the fixture format against the repository's declared frame format in `20261226T220717763Z-2740-7k0nkk`. The Rust laws are staged at `semio-s-artifact-cad-cad-modes --test cad_modes_window_config` for the managed lane.

The earlier optional camera gate typed a catalogue title in a general search box and pressed Enter without confirming a matching choice. The renderer can submit such a draft as raw text. The new gate opens the Shape Actions catalogue and clicks its exact localized Top View row. `data-camera-json` reports the guest projection as a string, so the gate now requires `projection === "orthographic"`, the +Z pose, the changed IndexedDB pack digest, and exact camera, scene and row identities after reload. Any kept-window refusal also fails the opt-in. Node syntax `20261226T220552464Z-98531-3scpi4` and exact rc5 static preflight `20261226T220707020Z-2211-b9dcts` passed. A browser retest needs the rebuilt native guest.


## rc7 Top View command activation

On packed release `0f39a1dc4dce`, the camera gate again stopped before mutation because the Shape Actions locator could not find the Top View row. The same candidate completed the normal browser workflow and its materials and plane report contained no browser warnings. Those observations cover the retained-wire refusal separately from a changed-camera replay.

The CAD editor manifest declares `mod+alt+shift+1` for `setStandardView` with `{view: "top"}`. The renderer matches the physical `Digit1` code when Shift is held and accepts Ctrl or Meta for `mod`. The camera witness now hit-tests and activates the Shape viewport, verifies that it owns focus and hover, and sends that published chord. A capture listener confirms the browser delivered a trusted physical Digit1 to the Shape host and that the renderer consumed it. If the guest camera fails to move, the report includes the local displayed camera and the current shelf entry alongside the original guest camera. The existing orthographic, +Z, changed envelope SHA-256, exact reload and no-refusal assertions still apply.

The orientation gizmo is rendered as R3F meshes without a DOM landmark for its individual faces. Its host landmark identifies the whole viewport. Command activation through the keyboard avoids guessing a canvas face coordinate. The witness at SHA-256 `bcae81d70ed1d0c54b3983eb5a2c6502913ca5cca0f5c320b29667cc9ace99a6` passed Node syntax in `20261226T222155899Z-45686-rlnj8m` and rc7 static qualification in `20261226T222159718Z-45843-m35eg1`. The exact browser retest is pending.


The first shortcut retest `20261226T222235656Z-47477-hg2kd2` confirmed trusted physical `Control+Alt+Shift+Digit1` with Shape focused and hovered. It stopped on the capture-time `defaultPrevented` assertion before observing the camera. The updated witness uses the platform modifier, reads cancellation after a macrotask for diagnostics, and waits for the guest camera result before deciding. Node syntax `20261226T222742919Z-71656-clvh5h` and exact static qualification `20261226T222743182Z-71657-x138w1` passed with harness SHA-256 `c9c845af8663e99cc7a791cf8c4ddb31f9ae808318dc54358dee56366add06a1`.

## rc7 large-document duplicate and reload

Guarded browser run `20261226T221847900Z-34007-6p6vgk` opened 415 objects from the isolated copy of the `edits400` profile and completed both whole Duplicate operations. Counts rose 415 to 830 in 7.3 seconds and 830 to 1,660 in 25.2 seconds. Every prior ID was retained. The final reload assertion failed after the bounded four-minute scene wait returned no visible IDs. The driver reports intermediate strings only on exit and maps an absent Shape host, a failed evaluation or an empty scene to the same array. It neither confirms a saved row before reload nor prints reload-time browser or actor logs. The recorded outcome is a replay timeout with an ambiguous scene read. It does not show that the stored bytes were lost.

The renderer sample captured after about five minutes has 1,526 samples of its main thread parked in Mach IPC. One dedicated worker had an active JIT or generated-code stack in all 1,526 samples. Other visible workers were idle. The sample supports a worker-side stall or expensive replay. Native symbols and operation phase are unavailable in that sample. The originating profile had a valid origin-scoped store and opened on rc7. Current replay of an old profile remains a confounder. Prior exact `3c5f0a81d422` passed both in-session copies and reloaded all 1,660 IDs in 152 seconds total, recorded in [large-edit-read-capacity-dec26.md](large-edit-read-capacity-dec26.md).

The shortest fresh replay control is one call of `production/full-copy-edge-run.mjs` in `VERIFY_RELOAD=1` mode, with the exact staged site URL followed by `production/full-copy-500.json 400 new`. It imports 400 fixture objects through the public chooser into a fresh browser context and asserts exact IDs and snapshots after reload. The existing `duplicate-size-run.mjs` with `SIZES=415 TIMES=1` prepares the same size using a fresh synthetic import and verifies one Duplicate. A dedicated two-Duplicate replay witness should then confirm the current saved row, record reload status with network and actor logs, and compare the final 1,660 exact objects. No additional browser was launched during this diagnosis.


### Archive save and load boundaries

The duplicate gate displayed both object sets and waited another eight seconds after each command. It issued no explicit save, backup or checkpoint. Browser `saved` means that the folder writer acknowledged a persisted archive and has no pending mutations. To tie that acknowledgement to the second Duplicate, read the selected document in IndexedDB `semio-browser-documents` using readonly `heads` and `archives` queries for the same key. Retain the timestamp, exact byte count and SHA-256, with bounded member metadata. The public Backup button also reads the stored archive from the selected saved row. Compare those bytes before and after reload.

The rc5 CAD dependency snapshot changes whole-document archive export from unsealed `print_document_pack` to `snapshot_pair`, which can carry a verified history head. The Store refreshes a retained head when more than 64 later operation payloads appear. It can omit a head during transactions, pending re-projection, supersession, checkout or failed snapshot encoding. The parent head reader and its eligibility checks are unchanged from the `w-v192r` comparator. Parent head verification copies the staged SPR and verifies and decodes the snapshot synchronously before it reports progress.

More importantly for CAD geometry, rc5 newly checks the head of each owned member in `🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`, in `verified_member_head` and its `BeginHydration` caller. It traverses the staged member SPR byte by byte, verifies the head and decodes the whole member snapshot before offering it to hydration. This adds a synchronous load boundary for the large Shape model. The successful path then applies only later edits to the head, but hydration still decodes historic operation rows for the retained log. Native mutation hydration now has a batched receiving path. Archive status credits inner replacement work and records funded mutation and retirement progress. These changes do not establish which phase occupied the worker in the failed run.

If the fresh 400-object rc8 import/reload fails after the exact stored archive has been acknowledged, capture that smaller case. If it passes, run one fresh rc8 session with 400 imports, two complete Duplicate batches and a single hard reload after the stored 1,660-object archive is acknowledged. On reload sample `[data-semio-document-opening]`, its progress label and step count, the selected saved row, and terminal browser, network and actor events. From there, the discriminating native measurements are Shape member ordinal and SPR/head snapshot extents, time in `verified_member_head`, the accepted or declined `open_from_head` result, and hydration's phase, operation and retirement marks before replacement. The 120-second shell unopened warning is keyed to unchanged steps. The native 30-second idle cap only advances when the native job reaches its observation point. This audit used source and existing evidence only.


### Fresh f84 import gate

Run `20261226T222842334Z-74021-teohzd` completed the STEP round trip on the f84 pack. The independent 400-object gate stopped before invoking the file chooser with a 30-second click timeout. The editor reported no crash, and the check did not reach import, save or replay. `production/full-copy-edge-run.mjs` now follows the exact STEP witness by opening the Shape pane engagement overlay from its real keyboard-focusable toggle, searching for Import in the bilingual action tree, and selecting the exact scoped file-picker button. The gate labels the active phase in failure output.

With `VERIFY_RELOAD=1`, the gate waits for a saved current browser row, reads the atomic IndexedDB head and archive in a readonly transaction, and logs their document ID, archive size, timestamp and SHA-256. It then samples visible document-opening state, progress label and step text until one bounded reload restores the exact object snapshot. The final row must still identify the same document. Node syntax verification `20261226T223748903Z-13830-0gd6du` passed. No browser process was launched during the driver repair.


### Fresh duplicate replay escalation

The exact `64240550dc0b` run `20261226T224512845Z-47552-08w7w6` clarified that the fresh large-copy gate reached the built-in Shape viewport but had no browser documents band yet. It stopped before opening the import chooser, while trying to create another document from the unmodified example. The `example` destination now imports directly into the 15-object built-in model of a fresh browser context. Pass `400 example` after the site URL and `production/full-copy-500.json` to select this destination. The existing `new` and `emptied` destinations remain available.

Set `FRESH_DUPLICATE=1` to escalate that case. The driver accepts the same 400-file import, requires the current saved archive, selects all 415 exact IDs, and invokes the public Duplicate command twice. Each batch must preserve the prior object snapshots and double the unique ID count. The current saved document must publish different archive bytes after each batch, and the final one-reload check requires the same saved row and all 1,660 exact object snapshots. The disabled-by-default option uses the same opening-phase evidence as the regular import/reload case. No browser or Rust process was launched for the harness change.


### Fresh 1,660-object save refusal and archive member limit

The exact `64240550dc0b` 400-object control imported 415 Shape objects, saved a 638,756-byte archive and restored exact objects in about 8.1 seconds. Stress run `20261226T225118435Z-61763-xnv2ve` saved its own fresh 415-object archive at 639,092 bytes. Duplicate doubled 415 to 830 in 6.5 seconds and the same row acknowledged a distinct 1,259,246-byte archive. Duplicate then doubled 830 to 1,660 in 25.4 seconds. The scene and its document ID remained mounted, but the next save reported `large`. The refusal said the last saved state was kept and later changes were outside it. The gate exited in the second archive checkpoint without invoking reload. Browser and actor error arrays were empty.

The exact 6424 renderer bundle computes the largest encoded member envelope and refuses it above 1,048,576 bytes. The native `OriginalDocumentArchiveAdmission` performs the same encoded extent check before it transfers the donor. Raising one side alone would allow saves the other cannot reopen. The already saved 830-object archive's total is above 1 MiB because this limit applies to one member envelope. The denied 1,660 archive was never written, so this run does not provide its exact byte counts or the refused member's ordinal.

The old cap was independent of native source grants. The general direct owned-envelope authority remains 256 KiB. CAD's SEMiO model member already declares the document history policy, with 80 MiB history file and frame authority and 160 MiB retained history allocation budget. Text and JSON field limits remain 1 MiB. The actor command stays capped at 8 MiB including its header, and the portable archive's aggregate authority remains 80 MiB. The shared encoded member policy now allows up to 4,194,304 bytes, leaving room for sibling envelopes inside the existing browser command cap. Both the TypeScript save check and the native load check consume the same canonical archive schema scalar. No field, frame, aggregate or allocation limit changed.

The five neutral cases span above the old cap, a representative stress extent, below the new cap, exactly the new cap, and one byte over it. In `20261226T230116777Z-87609-rnfopd`, independent Ajv agreed with production saved-state admission, actual archive serialization and re-decoding, and the public TypeScript export. The staged native paged-admission law checks the same cases, confirms that validation neither copies nor allocates the member's payload, and verifies that the original bytes remain with the donor. Native compilation and a new exact browser save plus reload of all 1,660 objects are pending. No Cargo or Chrome run was admitted for this change.


### Fleet requester lock preflight

The exact local guest and fleet build were queued behind the host memory guard. Fleet `cargo build` had reached requester preparation before dispatch, where it always invoked guarded unlocked Cargo metadata to ensure the project lock. Worker memory requests do not control that local preparation, and the declared command had no option to reuse already-pinned lock evidence.

The declared light `repo cargo --store=shared --configuration=prototype -- metadata --no-deps --locked --offline --format-version=1` read the live CAD manifest in `20261226T231827690Z-43663-my2rww`. It reported the Hub as `workspace_root`. The same command succeeded in synthetic run `20261226T231904539Z-46637-cb9lqp` when the lock omitted one workspace dependency. Its `resolve` was null. Read-only inspection alone therefore cannot establish a current Cargo.lock. The canonical receipt check in `20261226T232005561Z-50029-adfsht` found no live receipt for either the Hub or the selected CAD component before the fix.

The fleet preflight now uses the light metadata result to identify the owning workspace. A canonical receipt must match that workspace's lock, all recorded manifest content, and every workspace manifest listed by Cargo. Without that proof it runs guarded, read-only locked metadata with dependency resolution. Only a recognized stale-lock refusal reaches the existing guarded path-only refresh. Registry failures, missing manifests, and an interruption do not trigger a retry. The owning workspace lock is also the source of the before/after digest. The neutral corpus passed 12 tests in `20261226T232240665Z-60481-z4ox5a`, including Ajv fixture validation and an independent SQLite decision oracle.

To invoke the current checkout's TypeScript fleet command without replacing a promoted worker generation, run `repo tools exec bun -- -e` with the exported `runFleetCliV1` from `🏗️build/🚢️fleet-status/⌨️command/🟦️.ts`, passing `process.cwd()`, `process.argv.slice(1)`, `process.env`, and the ordinary output callback, then pass `run --on …` after the Bun `--` delimiter. The argv mapping was observed in `20261226T232304281Z-62155-a8w2aw`. This route still uses the normal coordinator, signed pins and worker admission. A no-receipt requester still needs capacity for its guarded verification. A separate declared mode could pin an existing lock and defer currentness verification to the worker's locked build, with refusal on drift. That would need a public operation policy change and end-to-end pin/admission coverage.

### Explicit worker verification of the Cargo lock

The fleet requester can use `--worker-verify-lock` on `cargo build`. The flag is declared in the remote-operation schema and is consumed before forming native operation arguments. The ordinary verified-refresh route remains the default. The opt-in calls only light locked no-dependency metadata locally, resolves the actual workspace root even for a nested component, and sends exact revision pins for the selected manifest, owner manifest, and existing owner lock. Missing, empty, changed, or locally overlaid pinned files refuse the operation. The coordinator rechecks the pins before building each request. The worker's existing replica pin admission checks them against its checkout, followed by its usual capacity gate and the declared native `build --locked` route. The explicit option disables local fallback. Stale dependency contents consequently fail on the worker under Cargo's locked contract.

The exact release package is `semio-hub-cad-component`, selected from `🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust`. Live read-only pin proof `20261226T232932404Z-84996-fh447b` reported the selected manifest at SHA-256 `278f43948fb25034f25be51a448f1bda99db41db46038ca44a9ba919b6797f39`, the Hub manifest at `8c47dd1d1d4152c883b7339f63257364699743da1bca29449c0fd81e5f1ef56d`, and the Hub lock at `7dc42f23d90685f9543eec089ef71d37377d66bfbabe16f9dfaad6b63abadf10`. The policy and source setting, refusal cases, canonical nested pin paths, and native route lock declaration passed 14 tests in `20261226T232940919Z-85664-wfatxi`. Ajv validated the language-neutral cases and SQLite gave an independent selector decision. This check launched no builds, worker dispatches, or promotions.

```sh
repo tools exec bun -- -e 'import {runFleetCliV1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🟦️.ts"; process.exitCode = await runFleetCliV1(process.cwd(), process.argv.slice(1), process.env, console.log)' -- run --on any cargo build --worker-verify-lock --configuration=release --target=wasm32-wasip2 --packages=semio-hub-cad-component --output="$CAD_OFFLOAD_OUTPUT" '🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust'
```

### RC10 hydrated member input retirement

Exact packed `9bd4062ddf58` saved all 1,660 objects in a 2,497,834-byte archive before reload. Run `20261227T031810822Z-68288-tcgw3l` reached `OpeningMembers` and expired in `member-open.retire-input`. The deterministic browser replay `20261227T032823413Z-92220-dz7no2` read the saved archive fixture at SHA-256 `55fa8bba99400bec148fdc8639452d49669ef441b4203de215a3f518d51576b3` and reached the same wait. Its full native diagnostic names `member-open/member` at member ordinal 1 and a zero-release quote, with almost 50 million fuel remaining, the deadline unexpired, and no progress or release across repeated funded turns. Window renewal is downstream of candidate publication, which this replacement had not reached.

The hydrated Store stays retained during `RetireInput`. That phase closes the original history witness, which still owns the archive input, before releasing the member for publication. The shared quote used cancellation priority and selected the Store's zero-byte first action. Both the standard maintenance ladder and the repeated load unit widen the retained loan only as needed for the quoted work. Release of the witness's emptied page-directory allocation requires its whole physical extent. With the wrong quote, the scheduler can repeatedly admit the phase without funding the action it performs.

The scoped correction separates the next opening quote from cancellation retirement only at this seam. The typed member and both macro layers forward the opening quote. `RetireInput` quotes its history witness. Once a member is ready, the replacement returns to the existing close quote for the remaining original source loan. The byte limit, pagination, atomic release, cancellation, and compute budgets all retain their existing policy.

The frozen patch is `🗑️generated/rc10-member-open-demand.patch` at SHA-256 `5bc89c28bb62c56ce3b4c7296a875e772987ed709c757cb714f74726c7858023`. Its four absolute paths are rooted at `🧰️framework/🛍️products/💻️os/🔨️modules` in this order.

| Frozen relative path | Patched SHA-256 |
| --- | --- |
| `🏪️store/🧩️composition/🚪️open/🦀️.rs` | `4ed55f19a0f7e05e163113ff5c282ad756cb0655eacd45da3e5a2b029f56b891` |
| `🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs` | `b84a854d814885e8f678c2542f3b68b80ee5f1868e6de0bcdda3d89a5fde79d4` |
| `🏪️store/🎲️space-members-macro/🦀️.rs` | `7712c2415b0496098c8ae6073e847b1ffea96c171c5d4c6207e307bfa93a1976` |
| `🔌️plugin/🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs` | `eee0a9ae2681a83578c99897191836a4512a3e2dc1f9d5d21e939d970985fb74` |

`opening_replacement_quotes_whole_input_before_publishing_member` exercises normal native composed replacement. It checks the quoted whole input, zero released bytes with a one-byte short loan, and the exact released extent when funded. Ajv validated the existing neutral physical extent fixture and the independent SQLite oracle reproduced the one-page boundary (4,097/4,098 bytes) and a synthetic 611-page boundary (2,503,877/2,503,878 bytes) in `20261227T033103862Z-98803-3jprv5`. The Rust regression and packed browser recovery still need execution. The parent release run submitted the frozen native patch in `20261227T033057058Z-98556-we8hui`; this diagnosis launched no Cargo or browser.

#### Focused host-native regression

The checked-in Rust companion `semio-plugin-tests-08` is a root workspace member and has a lockfile entry. Its library mounts `plugin_builder_contract_tests_1`, which includes Part 1 X and the replacement regression at module scope. From the live repository root after host capacity is available, the declared single-job ingress selects exactly that test:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -j 1 \
  --locked --offline --manifest-path Cargo.toml -p semio-plugin-tests-08 --lib \
  plugin_builder_contract_tests_1::opening_replacement_quotes_whole_input_before_publishing_member \
  -- --exact --nocapture --test-threads=1
```

The native storage image has a prototype allocation, but no matching executable, unit-run record, or target receipt was verified. The prototype/release provenance and bounded unit histories had zero references to `semio-plugin-tests-08` (`20261227T034418628Z-49396-f7u21g`, `20261227T034430273Z-51039-7um9ea`). The private RC11 source cut has the production patch without the live test source (`20261227T034442157Z-52641-36fscf`). The running Wasm release therefore supplies no native test executable. The read-only capacity sample reported −591 MiB admission headroom across 11 grants and two queued requests. The focused run was left unstarted.

#### RC11 Cargo parent booking and final compiler admission

The first child of process 98556, `20261227T033057058Z-98556-we8hui`, cached its dependency work and ended with Cargo status 101 after the final primary `semio_hub_cad_component` wrapper waited 120 seconds for broker admission. The diagnostic was the plain `[admission-tempfail]`, without an owned-growth acknowledgement or an RC11 final-unit RSS measurement. The manifest, unit type, and profile are confirmed in the failed subprocess command. It was `wasm32-wasip2`, `cdylib`, release, `-C lto=off`, and 16 codegen units. The same process's retry `20261227T042833132Z-98556-q28q1p` queued at a whole-parent forecast of 8,538 MiB. The native waiter had 2,686 MiB fixed, one 5,852 MiB unit, a separate 2,112 MiB reduced-start floor, and one preferred job. Its grant `c3ce13ff879930212b1144618e8ae876` was subsequently admitted at 2,213 MiB, with a 2,048 MiB per-job envelope. The retry reached the final unit again and issued the same compiler queue tempfail and a unit-cache retry. No dependency rebuild or successful final compile can be inferred from that event.

The 5,852 MiB value is exactly the promoted launcher's retained flat `cargo-peak-hints/semio-hub-cad-component.json` high-water record (`20261227T043733817Z-96203-huz4yq`, `20261227T043758698Z-97103-0ci4bg`). It is a forecast, grounded in older recorded units. Read-only inspection of `.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl` found three completed samples of the exact profile-and-target key at 5,088.625, 4,970.531 and 4,838.766 MiB RSS, respectively (`20261227T043632221Z-94041-mdegwi`). The oldest measurement with the authored 15% factor rounds to 5,852. The current three comparable measurements give a 5,076.816 MiB R-7 p95 and a predicted 5,839 MiB. The latest one is the RC10 final artifact publication on lane `pb5dd9`, cache key `78d92b2ad68df2883e3e45a17d2cee904cf49d324d6ea5718596e18b6c4378a1`. The previously reported 3,798 MiB growth referred to additional grant, while the independent final-unit RSS was 4,838.766 MiB. The annotated 8,500 MiB legacy thin-LTO carving entry is a separate policy input and does not explain this 8,538 MiB Cargo request.

The compiler broker keys observations by package, crate, target, profile, LTO, codegen unit count, and artifact type. It predicts this final from comparable local unit observations with 15% headroom. It asks for supplemental capacity above its allowance, then separately requires physical room because the exact primary linked Wasm component is strict. The physical calculation subtracts 15% of total host memory and the unrealized charge of other running units. The strict route cannot enter on the ordinary timed-out fallback. Warden guard/danger or excess swap can also hold it. At 16,384 MiB physical, the current 5,839 MiB prediction requires roughly 8,296 MiB reported available if there are no other unrealized compiler charges. Samples during this audit reported 6,556 and 6,184 MiB available. Increasing a parent reservation alone would not satisfy the physical check.

The supported continuation is the current guarded warm lane when physical room recovers or an admitted worker with sufficient physical headroom and the same verified source/input. Current repository source has already separated the compiling startup estimate from whole-run or package peak hints. It still preserves the strict per-unit check. The earlier admitted single-threaded linker result `20261226T144022238Z-89764-c7jbsm` offers one final-target-only diagnostic option (`-C link-arg=--threads=1`), but RC11 already uses LTO off and symbol stripping. That linker argument has no separate broker history key and cannot establish a lower RC11 reservation from the evidence on hand. No cache record, environment policy, or running job was changed during this audit.

### Static-site held update notice

The shared boot installer already imported `installHeldUpdateNoticeV1`, but the update module was missing from live source and the checked local frozen sources. The packer already emits `/semio-update-worker.js` and appends its release digest. The worker installs routes, claims clients only on activation and leaves waiting updates under the browser lifecycle. Those authored files and the private CAD release were kept as found.

The restored module registers the declared root ES module worker and recognizes an already waiting worker or a later `updatefound`/`statechange`. The notice appears only when the site's own update is waiting behind an incumbent. The browser remains responsible for activation. The prompt tells users to save their work and reopen the site after closing its tabs. It offers English, German, or both for unsupported language preferences, with language-tagged text, a polite accessible live region and a keyboard-operable dismissal that restores prior focus. An unavailable or refused registration leaves startup usable. The module sends no activation message and does not reload or navigate.

The focused notice and adjacent boot suites passed 25 tests in `20261227T055610296Z-6709-d458ho`. Ajv validated the neutral lifecycle cases, JSDOM supplied DOM and event behavior, and DOM Testing Library independently resolved status and button roles. The real live boot installer bundled successfully in memory with its root worker registration present (`20261227T055515046Z-4221-zkc8gh`). The exact browser package run is separate.

| Relative to static-site boot | SHA-256 | Scope |
| --- | --- | --- |
| `🛡️update/🟦️.ts` | `8f6cc63bd816bed3a089dda4dd72d94f4a49d065b283bb54e5b26adb1f3f82da` | Restored update notice |
| `🛡️update/🔣️.json` | `32a57906a8a7c29e7efa879cd8d233662f0546d1f9078e1e134ddc5f841c2e00` | Worker registration and translated text |
| `🛡️update/🧪️tests/🟦️.test.ts` | `ed848e406eac47c3ff01f5d232fef42384d0e252a1db17f15da237eb44f6c75d` | Lifecycle and accessible focus regression |
| `🛡️update/🧪️tests/🔣️.json` | `54390b3e93c499c19387011abc89b29c9a922dc42235f93b8ceb34712d093388` | Language-neutral lifecycle cases |
| `🚪️install/🟦️.ts` | `9093753ae5dfd7a1e61e6875b3df774b40ae1cd7c74619f82a229d4720e1c0a1` | Unchanged peer boot installer |

### Shared plugin worker capability contract

The live plugin module store worker imported `PLUGIN_WORKER_CAPABILITY_V1` from a missing sibling module. The handler was the sole live reference, and the checked frozen sources had no authored capability file. The restored JSON schema defines the exact versioned request `semio.plugin-module-store.capability.v1` and the existing boolean `true` reply. The TypeScript module exports the schema's literal. The worker's existing handler sends the reply only through the first supplied message port. The worker source, RC12 snapshot, and Pages checkout were kept as found.

The language-neutral cases exercise the actual bundled worker message handler. Ajv independently validates the probe and acknowledgement. The contract test checks an exact probe, missing ports, a different version, a similar activation message, a wrapped token, and a wrong type. A second supplied port receives no reply, and the capability path neither claims clients nor requests activation. The full capability, pack, boot, publication, installation and CAD Pages suites passed 81 tests and 634 assertions with exit 0 in `20261227T060245769Z-21926-bx73zo`, using the ticket-generated output root. That run preserves the real nested CAD release path. Its fixture now uses a shorter scratch directory prefix so its staging and backup paths stay within the existing 256-unit limit.

| Relative to plugin Hub source | SHA-256 |
| --- | --- |
| `👷️capability/🟦️.ts` | `9b3ed26355249105cb7b5629b7639a95bc7b7aa1f66669c07036c5c87b681a2b` |
| `👷️capability/🔣️.json` | `6ed6270fd60617a6f1f48159cf63448270bce07ce307eabd62601e16931d6178` |
| `👷️capability/🧪️tests/🟦️.test.ts` | `fe99958565ec118dcf79cdfd2ae42e9d8e4a42d57565be05d716b5635b1f9fe1` |
| `👷️capability/🧪️tests/🔣️.json` | `fd1d88d0e315d1e5a87bd6c31fdd520f32a868d9ef7ab3687061303e51ca0e73` |
| `👷️service-worker/🟦️.ts` (unchanged) | `100c223059b4d35b6f2406704fc94cbcb27c95aa7894696bd59010b6d8418368` |

The `🌐️static-site/📦️pack/🧪️tests/🟦️.ts` scratch fixture change is `37f021b5472221bc2d1467aae9b34cf61428352ab1615dad72da5b20d6a1018c`.

### Exact RC13 held update in two controlled tabs

Run `20261227T075750573Z-35227-etf6xr` swapped the actual RC12 and RC13 worker scripts in one local origin. Both existing tabs held controllers before the update. The first tab had the CAD drawing loaded. Chromium showed the waiting notice with the new worker in `installed`, and Dismiss removed the notice while the worker was still waiting. Both document time origins stayed unchanged, the CAD drawing remained visible, and neither tab emitted a page error. No simulated filesystem or worker content was used.

### Final publication and worker suites

The full focused release suite passed in `20261227T080229392Z-46752-yldknt`: 82 tests and 641 assertions across nine files. The distinct gzip deflate regression proves compressed-only marker bytes are accepted after integrity and decoded-content validation while gzip filename metadata and modified part files are refused. Python independently decoded the same neutral fixture in `20261227T075904370Z-38556-yekspy`.
