# 📊 Crates before and after: what compiles, with its proof

Only real compiles count here. "Green" means: no error, libraries only, prototype profile, darwin-arm64, unless the line says more. A green copy is not live: the last column says whether live has the same texts.

| Crate | Before | Now | Proof (remote-exec, g1-m10) | On live? |
|---|---|---|---|---|
| semio-plugin | red since the waves of 1 January | green | 05:35, 06:35, 07:02, 07:32 | see "Red again for an hour" below |
| semio-ui-runtime-presentation, semio-os-io, semio-framework-job, semio-os-channel, -channel-archive | red | green | 05:35 | yes |
| Nest 2D, whole crate | red | green | 07:02, `nest-2d-whole` | yes, its last stage seen live 07:35 |
| Nest 3D, whole crate | red | green | 07:32, `nest-3d-three` | not yet: waits for `compiles-stdio-contract` |
| stdio contract crates (media-export, part21 and those above) | red: live names files nobody had sent | green | 07:32, same run | not yet: same stage |
| semio-plugin-host-shard-custody, -shard | red, seven errors | green, with lock and `--locked` | 07:13, `shard-small` | not yet: two stages, released |
| wgpu bridge, native Shell | red | not reached | 07:26 stopped at the plugin file below | no |
| IFC 4, 4x3, 2x3 | red | not reached | 07:19 stopped at the same file | no |
| Energy, Puzzle 2D and 5D, Trinity | red | not tried | waits behind the bridge | no |
| hub's whole workspace | not proven | not tried | | |
| browser Shell | did not load | loads by reading (1,550 files, no fault), **seen by nobody** | needs four browser builds | yes, its texts |

## Red again for an hour

From 06:33 until the mend landed (seen live 07:29) semio-plugin was red on live, and with it everything above it. What I had reported at 06:01 as green and live did not hold.

- **What happened:** at 06:01 the mended text of `🔌️plugin/🪟️window/native-scene-lane.rs` landed. At 06:33:46 g1-m18 sent its own older text over it. Two lines were gone that the compiler needs.
- **Why:** that Mac had room and had received the newer text, yet kept its own. So neither a full disk nor a long queue was the cause, and part (c) of the new sync does not cover it. change-sets has it as a trial row.
- **How it was found:** only by the next compile, 46 minutes later.
- **Since 07:35:** `landed-and-sent-over.py` rings within a minute when an older text comes back over a landed one, and lays the landed text again if the sender loses nothing by that.

## Later on 2 January

- semio-plugin: red on live from 09:00:10 to 11:13:34. The six-hour rule of the sync laid two older texts of g1-m01 over g1-m15's. Mend compiles-tool-run-takes-its-admission 6de000fd…, green at 11:08:05 (check of semio-plugin, instance-jobs, tool-run, --locked), live 11:13:34. Its two tests were still running then.
- semio-plugin-host and 13 semio-renderer-wgpu crates: green at 09:03:36 with compiles-host-passes-two-names f3741f4a…, live 09:18:24.
- IFC 4, 4x3-step, 4x3-exchange, 2x3-base, 2x3-viewer: green at 08:12:57 with the IFC set, not on live yet. 4x3's editor was red with 19 errors; mended in f70c4fe3…, not compiled yet.
- Found red on live by compiles: zip-schema and what stands above it, Fem 2D and 3D engines and guards, IFC 4's model (a missing file). Mends laid: compiles-zip-reaches-the-catalog c3e3b078…, fem-calls-the-new-engine 264855b3…, the IFC set. Not compiled yet.
- 11:36: the whole project graph of live was read for the first time since 1 January; no file is missing any more (remote-exec, plan of the browser shell). The plan itself was refused by its budget: 1,296 projects against 1,000.
