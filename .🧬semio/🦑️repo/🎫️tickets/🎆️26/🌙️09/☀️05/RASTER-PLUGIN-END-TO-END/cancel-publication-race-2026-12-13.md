# Published Cancellation Race

Run `20261213T192821904Z-86987-9ipcgk` reports the semantic `interactive-job.cancellation-already-finished` during the input #33 `hostEvent` crossing; input #34 `cancelTypedOperation` subsequently encounters `actor-poll.terminal`, and #32 `selectPixels` is completion-unconfirmed. The crossing attribution alone does not prove `hostEvent` created the cancellation: the actor can still be driving earlier owned work. The direct Rust origin is `instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`: after matching instance, actor and generation, a published artifact/config/window-config with no earlier user cancellation raises `operation_already_finished_fault()`. `command-routes/.../🚦️actions/🦀️.rs` turns the fault into `OriginalTurnFailure`; the shard message handler sets `terminalPoll` when its actor API classifies the returned error terminal, and blocks later turns. It is not safe to treat the observed error as proof of the selection's final state.

The ticket-only source-bound candidate changes only that already-published matched branch to return the normal empty invocation with `output: DslValue::Bool(false)`. For this reserved action alone, `false` means cancellation was not admitted because a durable publication won; it does not mean the whole operation finished, was cancelled, or had no prior mutation. It neither alters the lease nor fabricates a selection. Unknown targets retain Null, and stale generation/foreign actor or instance remain rejected before this branch. Existing window matching was not changed and is not claimed to be newly enforced. The result requires the matching shell action/owner guard and a non-applied outcome; original completion alone retires the task.

The earlier proposed object would have allocated a vector and two strings without evident original-Source admission, so it was replaced with the allocation-free Bool variant. `DslValue::Bool` is a scalar enum variant; the staged native helper test checks zero observed allocation and independently compares JSON against `🧪️tests/🔣️cancel-publication-race.json`. The native-to-host pack invocation preserves output bytes, `invocationFromFrames` assigns decoded output directly, and the TS pack decoder's false tag returns `false` without truthiness fallback. TS pack false roundtrip passed `20261213T193745869Z-95956-z93qm9`; AJV fixture and five negative vectors passed `20261213T193742194Z-95806-mtztxh`.

Candidate generator `cancel-publication-race-candidate.ts` requires source SHA-256 `44981f9449f8e70cd625475b16984588ac40fa03f062fd1bf77c21e8ffe3bba2`; generation run `20261213T193753829Z-96258-hmnenh` produced candidate SHA `d2b49fca8c97fb8bead5e5f6d66d8f864467ab95e5d3fec58025535dd4753e5f` and `🗑️generated/cancel-publication-race-green.patch` SHA `170295d2fd5100c0fa21bc6046cac042dcc63c7cdd6758d96704f08214d8dd08`. The neutral fixture SHA is `2ed27c1421e6928dbe13dbfdb5c59e1045b30341fe7ebe05700006bc5ac572c0`. The patch adds the fixture and a focused helper test; the red patch references a helper absent on baseline, so it is a compile-red seam, not a behavioral red. Neither native candidate nor test has been compiled or run. Before landing, test the actual mounted exact-owner published race, stale/foreign and missing cases, no cancellation lease mutation, Source accounting and subsequent actor turn; verify native pack false bytes against TS and then run the staged owner crate and the 6194 public workflow. No live source was edited.

The fixture path and candidate digest in the preceding generation were superseded for V3: `🧪️tests/v.json` avoids the 256-character staged path limit, and the final candidate SHA is `ef1c4dac85c5f4526055c4813d3fd94ae39423f532a4412c85fc9aee1d3a452a`. See `aligned16-v3-staging-2026-12-13.md` for the receipt-bound composition and commands.


## Exact Dispatch Laws and V3 Release

The source-extracted Rust dispatch test confirmed the three publication-won cases failed with the old terminal fault in `20261213T195444363Z-12715-b1rk5k`. All 13 passed against V3 in `20261213T195429163Z-12424-w1e1xs`. Stand-ins preserve argument and lease observations for this fixture. Actual linked and browser verification remain separate. [Dispatch fixture](cancel-dispatch-extracted-law-2026-12-13.md)

The workspace-native helper request waited for a minimum 3,281 MB without compiling a unit. After the extracted regression passed, I stopped only the owned waiting request for PID 4842, verified its staging directory was removed, and launched the full five-source staged V3 Wasm release `20261213T195555677Z-13962-lqjxgs`. Existing 6186 and 6194 preview processes were left running.


## Promotion Evidence

The ticket-only nine-path promotion script passed exact local preimage and staged candidate checks in `20261213T201641794Z-32653-3a1dqm`. It requires the five-input release and artifact proof, verified browser package and the distinct 128 run with a real exact false, actor health and full Bucket/Undo/Redo, printed from the actual 6195 origin. The latest browser transform/syntax preflight passed in `20261213T201651053Z-32792-vyhdnu`. No live promotion ran.


## Native Release Retry

At 20:48 UTC the first staged release `20261213T195555677Z-13962-lqjxgs` stopped before final linking after 878 compile lines. Inner Cargo `20261213T195751914Z-16014-1ld6mn` returned a repository custody conflict for `4P8qENMWdIwPxmxk8vhqjw.json` with `Source changed while reading`. It supplied no successful compiler receipt and no V3 guest was served. The exact failed capture was retained as `aligned16-v3-failed-custody-16014.json`. Both the existing short staged overlay and compiler lane p154f9 were present before the identical source-bound retry `20261213T204920686Z-58124-j599ao`. The user-facing normal React preview remains on 6186.


## Receipt-Verified V3 Link

The identical warm retry `20261213T204920686Z-58124-j599ao` completed and verified the compiler inputs. Inner Cargo `20261213T205108237Z-59058-3xt3xm` linked in warm p154f9 with a final 4,632 MB grant after managed growth. The successful compiler capture covers 1,076 units. Receipt SHA-256 `4a953ff13a247cb29db810767e40544ba27eb936ffb4269c99d8b9291a7708e3`; retained raw Wasm SHA-256 `6eb7988ace46f1d632e2184911bcb4bffebf828d7771900fa1e12c6f7de8f5fc`. Five exact candidate source inputs matched. The ordinary React package and plain benchmark began in `20261213T210230854Z-65672-6kxve5`. The real cancellation window still requires the separate headed control.


## Ordinary React Package and First Tasks Probe

Plain headed package run `20261213T210230854Z-65672-6kxve5` passed. Bucket produced the expected asset `image-8fcaee502baaf602` and settled before the Wand click. Wand showed 136 black and 104 white outline pixels at [560, 471, 655, 520] in a 1152 × 992 overlay after 2.948 seconds. Same-shell 6186 control took 21.450 seconds. Persistent 6195 owner `20261213T210427409Z-66904-zdv0b4` was started after the package run shut down its temporary listener. Independent run `20261213T210435425Z-67138-o840c1` rehashed the raw artifact, compiler receipt and all four actual served web files.

The 128 control `20261213T210440078Z-67186-i6hoes` saw the pending Wand but reached a healthy settled editor with no visible task during the cancel locator wait. It sent no Cancel, observed no disposition, and gives no evidence about the publication race. The larger real Tasks workflow is active to exercise a longer input-dependent operation. The stable user preview remains 6186.


## Real Early Cancel on V3

Headed public control `20261213T210637087Z-68217-ln3e0f` on 6195 passed with a 256 × 256 source and real German Tasks Cancel on `operation:28`. The previous 7 × 5 marquee and every original exported pixel survived. The next Bucket clipped to that exact marquee, and complete exported RGBA matched through Undo and Redo. This independently covers the active-cancellation route in V3. It does not show the publication-won false. The exact combined larger late attempt is `20261213T210931360Z-70044-58zrga`.


## Real Late Cancel and Live Promotion

Headed 6195 run `20261213T210931360Z-70044-58zrga` used 256 × 256 source pixels and waited 650 ms with the actual German Tasks button visible before clicking. Native Cancel input 34 matched instance 1, operation 2048 and generation 5 and returned literal false. The overlapping blur host event, input 33, returned null. The exact staged renderer mapped the authentic false to `not-applied` with `interactive-job.cancellation-already-finished`. The original Wand completed and replaced the earlier 7 × 5 outline without changing any source pixels. The task retired, no actor terminal fault occurred, and a distinct same-instance operation completed. The next 7 × 5 marquee, Bucket effect, Undo and Redo matched all 512 × 512 exported RGBA bytes.

The renderer edit was introduced in the test browser as the exact reviewed candidate without altering the Cancel or ACK transport. The receipt and all four guest assets were independently verified separately. Guarded live promotion `20261213T211219659Z-71952-h1ikzk` then rechecked all nine live preimages, the raw compiler receipt and the four served bytes before replacement. Independent readback `20261213T211247692Z-72479-6dvein` matched all nine pre/post hashes in recovery archive `dfe052f9465a2ec271debb3afde681e03f3eaaec42514db967ed22e1a5643551` and verified that Vite serves the live exact renderer branch. The faster normal React editor stays up at [6195](http://127.0.0.1:6195/?plugin=raster&example=demo). Port 6186 remains available for existing tabs.

## Live renderer late-cancellation reproduction

Headed repeat `20261213T213244396Z-96294-jqfu5y` passed with the unmodified Vite-served production renderer on 6195. The test required the exact promoted source and Vite branch, and observed replies passively. It used the real German task button on a 256 × 256 source, with a 425 ms requested delay (427 ms observed). The instance 1 operation 2048 generation 5 Cancel command, input 34, returned literal false. The overlapping blur input 33 returned null. The live renderer reported the expected finished-operation refusal and the Wand completed without changing any source RGBA. The task retired, a fresh 7 × 5 marquee reached the same actor, and full exported pixels matched the exact subsequent Bucket, Undo and Redo. This independently exercises the live branch after source promotion.
