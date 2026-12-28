# 🛤️ Can drain polls starve a job step? (27 December, by reading and a simulation; nothing changed in the tree)

## Where lanes are arbitrated (host)

| Place | Rule | Can it starve? |
|---|---|---|
| `🎭️actor/📬️mailbox` `popNext` (one queue per actor key; command ingress, drain polls and job step batches share `command-ingress:<actor>`) | strictly highest lane, **no ageing, no share** | **yes** |
| `🎭️actor/🧵️turn-scheduler` `pickNextReadyActor` (across actors) | highest lane first, then every other ready actor in the same pass | no: it only orders the dispatch |
| shard worker `orderEnvelopesByLane` (inside one `ShardFrame`) | sorts one finite batch, all of it runs | no |

`startJob`/`stepJob` are not frames; the worker runs them under the actor's turn lock. Job step batches queue on `Background` (`ISOLATED_JOB_STEP_LANE`), drain polls on `UserVisible`.

## Proven (simulation with the real `TurnScheduler`, one actor key)

- One stream of `UserVisible` polls (yielding a macrotask between polls, as the drain does) does **not** starve: the `Background` step was admitted after 1 poll. The pick runs in a microtask, before the next poll is queued.
- Two or three overlapping streams starve it for ever (400 polls, not admitted).
- With the rule below on a copy of the mailbox: admitted after 5 polls; the mailbox laws and the new one pass 14/14.

## Confirmed in the browser (a212's capture, in the old host)

The step was asked on `Background` and never granted, while 354 `UserVisible` grants went by from two overlapping streams. So the freeze is this. Which two sources make the streams is in a212's capture, not traced here.

## The list

`🧾️edits/lane-bounded-bypass.json` (5 edits: the mailbox, its doc comment and one law), **not applied**; the live tree is shared and a212 builds the same rule in the frozen clone. The find texts occur once in the live files today.

## The merge

Mailbox, turn scheduler and frame lanes are identical to e9's sources; the job step lane was `Background` before too. `turn-dispatch` lost the crossing note `lane` (instrumentation). The live drain gained `createNoProgressWatchV1`, which ends a drain that shows nothing for its bound as `plugin.command-no-progress` (theirs; not examined further).

## Rule

A queued lower lane is passed over at most 4 times, then its head is served; in the mailbox only. It needs no knowledge of who waits. The other candidate (step the job in the waiter's lane) does not work today: the spawn effect carries job, kind and input, the host does not know who waits for it. The Rust twin `Mailbox` has the same strict order and should follow.

## Who else sits on `Background`

Every guest job the host drives (`driveSpawnedJob`: any `spawn-job` except `framework.reserved`, which runs inside the command that spawned it), the `job-completed` turn that hands its result back, and the commands `registerBrushMesh` and `installWorkshopCatalog`. So any spawned job could starve the same way (framework kinds: compose, infer, io-run, io-sniff, migrate, mutation-plan). Which of picture decode, export, text and checkpoint run as spawned jobs in draw, I have not traced.

## The Rust side (a9ff, 27 December, 15:05; by reading, nothing applied or compiled)

List `lane-bounded-bypass-rust` (after `lane-bounded-bypass`): the same rule in `Mailbox::pop_next`, `MAILBOX_LANE_BYPASS_LIMIT = 4`, one law per language over one fixture (`📬️mailbox/🧫️fixtures/🧫️bounded-bypass/🔣️.json`, 5 cases; expected grants computed by a separate Python model). The number is named in both languages, not generated: each law compares its constant with the fixture's `bypassLimit`. The pass count is not on the wire; a decoded mailbox starts counting anew.

**Other Rust queues**
| Queue | Order | Can a lower lane starve? |
|---|---|---|
| actor `Mailbox` (one envelope per turn, `drain_original_call`) | strict highest lane | yes; fixed by the list |
| actor `Scheduler`, across actors | overdue deadlines first, then weighted deficit round robin (8/4/2/1) | no, unless deadlines stay overdue |
| worker pools (native, wasm) | deficit round robin; stealing is strict, but only by an idle worker | no |
| storage scheduler (`🛎️services/💾️storage-scheduler`) | strict highest priority, bounded in flight | **yes**, under a lasting higher stream; not changed |
| db actor mailbox | System and Recovery strict, then deficit round robin | only below a lasting System/Recovery stream; meant so |

I found no queue called a strand scheduler in Rust, and did not trace what the red hover-move and drain/refresh laws hang on.

## The storage scheduler: no list, because nothing runs it (a9ff, 15:09, reading only)

This corrects "**yes**, under a lasting higher stream" in the table above: that is what the code would do, not something that happens.

**Proven by reading**
- No production code builds it: `StorageScheduler::new` occurs only in tests; `AsyncEffectExecutor::new` has no production caller either (stated at `🖥️host/⚡️effects/🧾️completion-sink-and-fault-encoding/🦀️.rs:18`).
- Only the guest imports `storage-read`/`storage-write` would use it (`🖥️host/📥️imports/🦀️.rs:683`, `:707`), with `ctx.lane` = the lane of the calling turn (`:345`; 0 interactive … 3 maintenance). Draw calls neither.
- So draw's document writes, history appends and checkpoint are not in it, and **no sender exists** that could keep a higher priority filled.
- The browser has no storage queue by priority. Its priority queue is the actor mailbox (`lane-bounded-bypass`); the effect backbone's mailboxes deliberately use one lane (`⚡️effect-backbone/🟦️.ts:191`); the store worker applies actions first in, first out (`🧷️actor-reservation/🎯️action-dispatch/🟦️.ts:122`).

**Guessed, not traced:** that the native folder endpoint and the browser's persistence behind that turn lane are first in, first out all the way to the disk.

## Drei Fragen (27.12. 18:06; Lesen, Aufzeichnung von a212, Simulation; kein Browser, nichts angewendet)

**1. „Bild später“ mit dem Umweg.** `times.mjs` misst `picture` erst nach `commit` und nennt fertig, wenn zwei Ausschnittfotos gleich sind: nie früher als `commit`, und „0 ms später“ kann auch heißen, dass noch gar nichts gemalt war. Die Zusatzzeiten (175–550 ms) sind ein bis zwei Fotodauern: in der Kur ändert sich nach dem Zählen noch etwas, in e10n meist nicht. Kein Überlebenden-Effekt: auch in den Läufen ohne Abbruch bei gleicher Last gleich verteilt. Die Regel selbst kann ein Bild nur verzögern, wenn fremde Hintergrundschritte warten und mindestens fünf Bild-Züge anstehen: Simulation 8 Züge à 105 ms: +25 ms (2 Schritte à 25 ms), +105 ms (105 ms), mehr nicht. 200–300 ms erklärt sie damit nicht. Nötig: das Foto muss die Füllfarbe in der Form prüfen.

**2. 105 ms.** Aufzeichnung e305-1: leerer Zug, `more-work`, ohne Wirkung, Median 104 ms (p10 18); mit Wirkung 0,5 ms, `idle` 0,2 ms; Verbrauch ~800 Einheiten. Ursache (Lesen): der Worker pumpt einen leeren `more-work`-Zug selbst weiter, bis seine Wandzeit (`DEFAULT_SHARD_BUDGET.wallMs` = 100) um ist (`driveShardTurnMoreWorkV1`), obwohl der Gast auf den Host wartet (Jobschritt), den Pumpen nicht liefern kann. Die zwei Quellen benennt die Aufzeichnung nicht; vermutlich Drain und eine Refresh-Schleife. Wurzel: der Gast antwortet `idle` (mit Weckgrund), wenn nur noch der Host fehlt.

**3. Regel „leerer Zug lässt den Wartenden vor“** (Simulation, Job mit 6 Schritten neben 2 Strömen): streng nie; 4 Umwege 2670 ms; „leer → nächste Abfrage auf Background“ 1410 ms; 1 Umweg 780 ms. Bild-Züge mit Fortschritt: streng/neu 840 ms, 4 Umwege 865–945 ms. Die neue Regel ist doppelt so schnell wie 4 und verzögert nie ein Bild; der Umweg bleibt als Netz. Liste `idle-poll-gives-way` (t79, 7 Änderungen, nicht angewendet; Law in Überlagerung rot mit alter Spur, grün neu 8/8).

## Parking a waiting hit test (a063, 27 December, 18:25; by reading, no list, nothing built)

**Who chooses.** `⚛️reactor/🔄️turn/🌀️poll-kernel-turn` answers `MoreWork` or `Idle` from `settle_turn_work` (`🔦️more-work-sources-and-tracing`). A typed operation counts while `has_runnable_tool_operation` (`🧾️typed-operations`) finds one that is not parked. Only one park reason exists: an outstanding Original read (`original_read_parked`, `DocumentOriginalReadWake`). A gesture job waiting for its scene returns `Yield` (`⚙️gesture-jobs`, `Ok(None)`), so it stays runnable. `next_wake` is the id of the first armed timer, not a deadline; timers reach the host as `set-timer` effects.

**Cure.** A second park reason on the mounted operation, shaped like the Original-read one.
1. The gesture owner says "waiting for the scene" only when `with_query` answers `Pending` and the scene's job has been emitted; otherwise it stays runnable.
2. On parking it arms one `set-timer` (250 ms hover, 10 000 ms press). The step ceiling `PATIENCE_STEPS` goes: a parked operation takes no steps.
3. Wake on: every `job-completed` of the instance (ok, fault, ledger failure), the timer, cancel, close, and a render that made the scene ready.
4. Then the turn answers `Idle` and the worker stops pumping.

**Lost wake.** The guest is single-threaded and the completion is a queued turn event, dispatched before the continuation scan of the same turn. So a completion cannot overtake the park. What can lose it: a wake source missing from 3 (the timer is the backstop), or a timer the host drops (opening queue, disposed actor).

**Laws (count turns).** (a) hover with the scene job outstanding: at most 2 turns until its completion, not hundreds; (b) completion delivered in the turn right after parking: the press selects; (c) completion that never comes: the timer ends the hover quietly and the press with its notice; (d) job faulted: same, without waiting for the timer; (e) cancel and close of a parked operation retire it; (f) an Original-read park is unchanged.

## Mittelweg im Worker (aa3, 27.12. 18:10; Liste `awaited-job-drive`, t80, nicht angewendet)

Der Worker sieht alles selbst: `spawn-job` geht als Wirkung durch ihn, `job-completed` kommt als Ereignis durch ihn, `cancel-job` beides. Kein Feld am Draht. Regel: solange ein Job aussteht, pumpt der Drive höchstens 4 ms statt 100 ms. Kein Urteil über „Fortschritt“ nötig: was etwas trägt, kreuzt ohnehin sofort; Rechnen daneben verliert nur je Scheibe eine Kreuzung (bei 13 ms je Gastzug und ~0,5 ms Kreuzung höchstens ~4 %). Ein nie gemeldeter Job macht nur mehr Kreuzungen, nie einen Stillstand.

Simulation, Job mit 6 Schritten (25 ms): 2 Ströme: heute nie / Umweg-4 2670 ms; nur `gives-way` 1410 ms (20 Kreuzungen); beides 210 ms (20); nur Deckel ohne Vorlassen: nie. 1 Strom: 780 → 180 ms bei gleich vielen Kreuzungen (13). Law in `⏳️drive-grant`: ohne Code rot, mit Code 3/3 (Überlagerung). `⏱️drive-yield-slice` ist unabhängig davon rot (Export `SHARD_TURN_DRIVE_YIELD_SLICE_MS` fehlt im Vertrag).

### List written (a063, 27 December): `park-waiting-operations`, 23 edits, NOT applied
Group `a063-park` of `apply-after-picture.py`; dry run fits and parses alone and after `t78`. Never compiled or run.
- **Parks** only with a timer already armed (`HostPark::parked`), and only while the scene job is out (`scene_mounted::preparing`). Every host input wakes (`HostWake`, matched exhaustively), so there is no list of wake sources to forget. Past its bound it counts again.
- **Second waiting source, by reading:** an ordinary command queued behind an unsettled one sits in `latest_wins_commands`, and `has_runnable_typed_operations` counted any entry there as work. Behind a parked operation it no longer does. Whether this is the second source in the capture is not proven.
- **Laws:** on `HostPark` with an explicit clock. **Missing:** a turn count through the reactor, and a law for the queued command.
- **Left:** if the host drops the timer and sends nothing, the operation waits for the next input of any kind.

**Stand 27.12. 18:15 (aa3).** `awaited-job-drive` (t80, 8 Änderungen) ist angewendet: ⏳️drive-grant 3/3, erzeugter Worker parst, Drive-Laws des Renderers 34/1 wie vorher. Rot auch ohne uns: ⏱️drive-yield-slice (Export und `shardDriveYieldDue` waren nie in der Geschichte; Law vom 17.12., Notiz `ts-host-fix-1212.md`: dort geht es darum, wie OFT der Drive nachgibt (alle 2 ms), nicht wie LANGE er pumpt), 1 Fall in bootstrap, 1 in succession. Host-Hälfte für ein `idle` vom Kern: Liste `idle-while-jobs-outstanding` (t81, nicht angewendet; Law in Überlagerung 8/8). Die eingefrorene Kopie (e11) hat denselben Drive.

**Stand 27.12. 18:20 (aa3).** Prüfung aller Zähler im alten Host (Tabelle in `🧩️e12/plan.md`) ergab zwei, die kürzere Kreuzungen früher auslösen; dasselbe gilt für den lebenden Baum nach t80. Deshalb t82 angewendet: Deckel erst ab `startJob` (nicht schon ab `spawn-job`), und eine leere Abfrage zählt für den 64er-Nachlauf nur den Anteil ihrer 100-ms-Scheibe.
