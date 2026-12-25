# Wave "work from g1-m03": layers (2026-12-23)

Source: `~/.local/share/semio/unpublished-edits-2026-12-23/g1-m03-dashboard-20261223T1859Z/` (`layer-detail.json` lists every file, caller and overlap per layer).

## Table

Order = lowest first. `new`/`changed` are against live; 52 files where g1-m03 is older than live are left out. `merged` counts merges already done; `review` = no clean base (both uncommitted, or older timestamp), merge by hand. `recent` = changed on g1-m03 since 13:00 UTC today: **ask the author**. `callers` = live crates outside the wave that depend on a crate of the layer.

| Layer | Content | Crates | Files | new | changed | merged | review | recent | callers |
|---|---|---|---|---|---|---|---|---|---|
| 1 | process, filesystem, CLI outcome, workspace, tree index, host capacity decision and gate | 29 | 174 | 74 | 92 | 0 | 8 | 25 | 207 |
| 2 | tickets, goals, todos, blockers, events, statutes-side repo tools, task model, fleet HTTP | 24 | 205 | 76 | 128 | 0 | 1 | 2 | 81 |
| 3 | host capacity, agent sessions, CLI commands, cache budget, test-file, preflight, dashboard fleet model | 23 | 195 | 72 | 109 | 0 | 14 | 32 | 26 |
| 4 | graph, scheduler, leases, run record, test runner, daemon wire, registry | 22 | 248 | 80 | 160 | 0 | 8 | 35 | 27 |
| 5 | dashboard daemon, preferences, inventory, labels, gateway, console fleet/host/projects | 21 | 236 | 135 | 98 | 1 | 2 | 19 | 10 |
| 6 | console kernel/terminal/web, terminal, dashboard root and command registration | 7 | 95 | 75 | 19 | 1 | 0 | 0 | 2 |

Needs: each layer needs the layers above it in the table (1 needs only live). Every layer: its `Cargo.toml` files, root `Cargo.toml` members (additions only), `Cargo.lock` written by a Cargo run in the Rust slot, its tests and fixtures.

## Not yet covered by these counts

- Counted are files the Rust crates name. TypeScript of the same work, docs, schemas and tests that no crate names come from the recovery session's full save (`unpublished-edits-2026-12-23-full/g1-m03`); they are assigned to layers when it is complete, and can raise a layer above 256.
- `callers` is the real risk: a changed signature in a layer breaks those live crates. Only the build proof shows which; their g1-m03 versions then join the layer.

## Who else has files open

- Recovery session (confirmed): owns `🤝️shared-worktree/🌿️git/🗂️history-paths/**`; shares `🌿️git/{🦀️.rs,🟦️.ts,📚️committed,🧪️tests}`, `🔁️replica/{🟦️.ts,engine-refresh publish,⚙️engine,packgate}` (ask before staging).
- Replica engine: not in this wave. "Publish changes as complete logical groups": asked, no answer yet.
- Other stage folders touched in the last 3 days that hold files of a layer (many may be finished):

  - layer 1: health-record-stage (2), health-refused-stage (2), stage (1)
  - layer 2: history-paths-port-stage (1)
  - layer 3: stage (4), overlays (2), stage-overlays-mcp (2), health-record-stage (1), guard-status-stage (1), health-refused-stage (1), stage-quickcheck-stage (1), known-reds-stage (1), stage-mcpleftover (1), stage-evening (1), overlays-owned (1), git-pack-audit (1), content-store (1), held-pass-stage (1)
  - layer 4: known-reds-stage (1), agent-mesh-start-stage (1), stage-overlays-mcp (1), overlays (1), agent-mesh-keyed-stage (1), stage-quickcheck-stage (1), agent-mesh-stage (1), scheduler-failure-causes-stage (1), stage-evening (1), stage-spoolpin (1), stage-unitkey (1), check-unitkey (1), check-spoolpin (1), stage-check-all (1), health-record-stage (1), health-refused-stage (1)
  - layer 5: stage-check-all (2), stage-check-leases2 (1), stage-compress (1), check-unitkey (1), check-spoolpin (1), check-leases2 (1), overlay-hub-stage (1), land-status-stage (1), stage-hub (1), check-landsignal (1), check-landqueue (1), stage-landqueue (1), check-overlaypin-red (1), check-hub (1), gates-side-by-side-stage (1), stage-hublink (1), stage-overlaypin (1), check-overlaypin (1), stage-landfix (1), check-overlayproof (1)
  - layer 6: —

## Ask the author

- All `recent` files (list per layer in `layer-detail.json`, `changedSinceNoon`).
- `🖥️terminal/📂️sources/🦀️.rs`: on live, not on g1-m03, whose `🧱️core` names `🧭️views` instead. Deleted on purpose?
- `🖥️terminal/📡️sessions/🦀️.rs` (live 1372 lines, g1-m03 304): 13 hunks, merged with reasons when layer 6 is prepared; nothing of live is dropped.
- The console ticket's own open ends: iOS app never built (no Xcode), Windows and Linux only cross-checked, never run live. The mobile app is no Rust crate and is not in these layers.

## Files for the user or the author

| File | Size on g1-m03 | Problem |
|---|---|---|
| `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json` | 1279353 B | too large for the mesh read; live has 1279353 B, content not compared |
| `🦑️repo/…/📚️library/🏗️build/🚢️fleet-status/🧪️tests/🧫️fixtures/🖨️views.json` | 1272116 B | too large for the mesh read; live has 1271551 B, so it differs |
| `🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/📄️string-token/🔣️.json` | none | named by a test, absent on g1-m03 and live |
| `🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/own-recovery.json` | none | same |
| `🔨️modules/🧪️tests/🧫️fixtures/🔃️ordering/🔣️.json` | none | same |
| `🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🎟️work/🧪️tests/📥️bank/🦀️.rs` | none | same |

## Crates per layer

**1:** `⚙️runtime/🗣️language`, `🏃️process/🏗️build/🌡️host-capacity/🎫️gate`, `🏃️process/🏗️build/🌡️host-capacity/📏️decision`, `🏃️process/🏗️build/🏠️machine-state`, `🏃️process/🔖️identity`, `🏃️process/🪓️termination`, `🏃️process/🪓️termination/🧱️job-limit`, `📁️filesystem/🏷️file-claims`, `📁️filesystem/📝️workspace`, `🖱️ui/🎨️styling`, `repo:⌨️cli/🚥️outcome`, `repo:🎛️dashboard/🧱️invocation-catalog`, `repo:🏠️workspace`, `repo:📇️tree-index`, `repo:📐️model`, `repo:📚️library/🏗️build/⏱️profile`, `repo:📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http/🔒️tls`, `repo:📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready`, `repo:📚️library/🏗️build/🔬️test-file/🧬️schema`, `repo:📚️library/🏗️build/🔬️typecheck/📋️plan`, `repo:📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/🌳️tree-epoch`, `repo:📚️library/🏗️build/🚢️fleet-status`, `repo:📚️library/🏗️build/🧭️invocation/🗓️schedule/🔑️identity`, `repo:📚️library/🏗️build/🧹️cache-gc/🚪️removal-door`, `repo:📚️library/🔍️discovery/🔡️js-regex`, `repo:📡️events`, `repo:🤝️shared-worktree/🚧️boundary`, `repo:🤝️shared-worktree/🚶️walk`, `repo:🧾️yaml`

**2:** `🌱️value/📦️paged`, `🖱️ui/⌨️tui/📺️terminal`, `🧬️schema/✅️validator`, `repo:⌨️cli/📡️event-stream`, `repo:🌳️tree`, `repo:🎛️dashboard/🏛️repo-domain`, `repo:🎛️dashboard/🖥️terminal/🏗️work`, `repo:🎛️dashboard/🖥️terminal/🚧️blockers-view`, `repo:🎫️tickets`, `repo:🎫️tickets/🧱️core`, `repo:🎯️goals`, `repo:📊️metrics`, `repo:📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http`, `repo:📚️library/🏗️build/🧮️task-model`, `repo:📚️library/🔍️discovery`, `repo:📜️statutes`, `repo:📝️todos`, `repo:🔗️graphql`, `repo:🗂️codebase`, `repo:🗣️languages`, `repo:🚚️move`, `repo:🚧️blockers`, `repo:🧑️contributors`, `repo:🧩️providers`

**3:** `🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run`, `🏃️process/🏗️build/🌡️host-capacity/📐️estimates`, `🏃️process/🏗️build/🌡️host-capacity/📡️sampling`, `🏃️process/🏗️build/🌡️host-capacity/🧬️schema`, `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema`, `🏃️process/🪪️agent-sessions`, `repo:⌨️cli/📇️commands`, `repo:⌨️cli/🧭️repo-cli/🔖️version`, `repo:🎛️dashboard/📊️fleet`, `repo:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store`, `repo:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget`, `repo:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records`, `repo:📚️library/🏗️build/⚙️operations`, `repo:📚️library/🏗️build/🏛️sealed/📊️status`, `repo:📚️library/🏗️build/🔬️test-file`, `repo:📚️library/🏗️build/🕸️graph/🚪️admission/📇️registry`, `repo:📚️library/🏗️build/🚢️fleet-status/📝️worker-report`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet/📜️contract`, `repo:📚️library/🏗️build/🚢️fleet-status/🛡️memory`, `repo:📚️library/🏗️build/🧩️units/📁️inventory`, `repo:📚️library/🏗️build/🧹️cache-gc/📋️status`, `repo:📚️library/🏗️build/🩺️preflight`, `repo:🚀️launcher/📦️workspaces`

**4:** `🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection`, `🏃️process/🏗️build/📜️run-record`, `🏃️process/🔒️leases/📋️status`, `repo:⌨️cli/🧭️repo-cli/🎮️command-framework`, `repo:🎛️dashboard/🌀️daemon/🧵️wire`, `repo:🎛️dashboard/🎮️registry`, `repo:🎛️dashboard/🖥️terminal/🗂️plane/📥️read`, `repo:🏃️test-runner`, `repo:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody`, `repo:📚️library/🏗️build/🏷️claims/⌨️command`, `repo:📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents`, `repo:📚️library/🏗️build/🕸️graph/🦀️rust`, `repo:📚️library/🏗️build/🗄️cas/📋️status`, `repo:📚️library/🏗️build/🗓️scheduler/🎟️ticket`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers/🌊️backlog`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers/🏗️build-state`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers/📊️signals`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers/🔌️context`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers/🩺️workers`, `repo:📚️library/🏗️build/🛫️prelaunch`, `repo:🔗️graphql/🗄️fs-context`

**5:** `repo:⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧒️process`, `repo:🎛️dashboard/⚙️preferences`, `repo:🎛️dashboard/🌀️daemon`, `repo:🎛️dashboard/🎛️console/📡️fleet`, `repo:🎛️dashboard/🎛️console/🖥️host`, `repo:🎛️dashboard/🎛️console/🗂️projects`, `repo:🎛️dashboard/🎛️console/🛂️gateway`, `repo:🎛️dashboard/🎛️console/🪟️view`, `repo:🎛️dashboard/📚️inventory`, `repo:🎛️dashboard/🖥️terminal/⌨️keys`, `repo:🎛️dashboard/🖥️terminal/⚙️settings/⌨️keymap`, `repo:🎛️dashboard/🖥️terminal/🌐️labels`, `repo:🎛️dashboard/🖥️terminal/🏗️work/📥️read`, `repo:🎛️dashboard/🖥️terminal/👁️fleet-view`, `repo:🎛️dashboard/🖥️terminal/📣️feedback`, `repo:🎛️dashboard/🖥️terminal/🚀️launcher`, `repo:🎛️dashboard/🧭️cli`, `repo:📚️library/🏗️build/🌡️host-capacity/⌨️command`, `repo:📚️library/🏗️build/🌡️host-capacity/💽️disk`, `repo:📚️library/🏗️build/🗓️scheduler/⌨️command`, `repo:📚️library/🏗️build/🚢️fleet-status/📥️readers`

**6:** `repo:🎛️dashboard/🎛️console/⌨️terminal`, `repo:🎛️dashboard/🎛️console/🌐️web`, `repo:🎛️dashboard/🎛️console/🧠️kernel`, `repo:🎛️dashboard`, `repo:🎛️dashboard/🖥️terminal/🌊️flow`, `repo:🎛️dashboard/🖥️terminal`, `repo:🎛️dashboard/🖥️terminal/🧱️core`


## Agreed borders (later)

- "Publish changes as complete logical groups": owns change-group, change-set, conflicts/holds, set files; has right of way in `🚉️land/` and `🌐️remote-execution/🛰️sidecar/`. g1-m03 changes there stay in this wave; send them the hunk list before such a file enters a stage.

## Stand 2026-12-24 00:05 CET (resting until the author of g1-m03 answers)

- Coupled-set cut (whole crates, no file changed since 14:00 or unreadable, no live caller outside the taken set, needs only taken or unchanged crates): 145 differing crates, 45 with open files, 29 fall to live callers, 70 to needs, 1 stands alone (`cache-gc/removal-door`, new, 11 files). Too little to land by itself; not staged. Data: `alone.json` in the g1-m03 copy folder.
- Layer 1 merge stays in `~/.local/share/semio/g1m03-layer1-merge/` (`decisions.json`), not buildable as is.
- Boot drift on live: an old grant does not survive a reboot. A grant is current if its boot instant is within 120 s of the anchor, or the process at its pid has the recorded start time; in both cases the holder must be alive with that start. `🧪️tests/⚓️boot-anchor` passes (9/9). The bootAtMs check live dropped is in the receipt, where the holder compares its own row and is alive in this boot; no gap seen from reading, no reboot was tried.
- Questions for the authors, when mesh messages work: to m03 and to m22: "Boot-time drift is solved twice (startSeen on live, identityProven/provenAcrossBootsV1 on m03). Which one stays?" To m22: "Why did the receipt drop the bootAtMs check in holder_drift?"

## Round 1: `repo dashboard web|tui` from an overlay (2026-12-24)

- Stage `~/.local/share/semio/g1m03-web-tui-stage` (not for landing yet): 13 new crates (commands, outcome, console kernel/terminal/web/fleet/host/projects/gateway/view, tree-index, cache-gc removal-door, shared-worktree walk), `🎛️console/🦀️.rs`, 4 dependencies on the dashboard package, 13 workspace members, the web/tui/cli verbs in the dashboard library (the voice pass-through to repo-domain and plugin-registry is left out). One m03 test file changed after 14:00 left out.
- Static closure: 102 crates of the console closure differ from live; whether any is needed only the compiler shows. 143 are equal.
- Proof: remote compile (`offload-saturation-stage-cargo-remote.ts`) found no worker with 3.5 GB in 33 min; retry with 2 GB, hub slot asked from the landing session.
- Still missing for a landable layer: usage text and README verb table, Cargo.lock entries, tests run.
