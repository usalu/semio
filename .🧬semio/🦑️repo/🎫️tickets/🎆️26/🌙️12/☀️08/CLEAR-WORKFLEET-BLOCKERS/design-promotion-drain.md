# Promotion drains, it never kills (lane DET design)

Status: design only. Code follows test-first after FLIGHT 88 LANDED; no live-tree edit is made before.
Worker feedback: "Promotion must not kill in-flight builds. Seal new code for new runs, and drain the old service instead of sending SIGTERM to running work." and "killing a run killed the service it owned".

## English

### What exists today (read, not changed)

- `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.
- `B/🏛️sealed` promotes a new content-addressed snapshot of the tool under a per-entry lock, keeps `keepPrevious` snapshots and removes the rest after `quietMilliseconds`. A promotion only writes the pointer; it signals nothing.
- `B/🏡️resident/🔄️reload` (`createHostReloadV1`): a running host service sees a newer implementation, debounces, starts the replacement first, then `drain()`s itself.
- `B/🏡️resident/🏛️service/🌐️host` (`drainAndExit`, `drainCutDueV1`, `supersededDrainDueV1`): a superseded service ends once idle, and `drainCutDueV1` cuts plans in flight and hands them over when no consumer awaits an answer or after a stall. A reload waits for `drainStallMilliseconds` without original work.
- `B/🏡️resident/🏠️machine-daemon` (`planDaemonHandoverV1`): per daemon `retain | drain | stop`, where `drain` is chosen by `inFlight > 0` only. Clients that are connected but idle (a run between two requests) count as nothing, so such a daemon is `stop`ped.
- `B/🏡️resident/⌨️command/🌐️host` `stop`: SIGTERM to every listed service pid, whoever uses it.
- `B/🌐️remote-execution/🛰️sidecar/🕸️graph/🏃️runner`: the graph read runner is started detached in a session of its own (good), but the service that a run spawned (`spawnHostServiceV1`) and the process-tree kill of a cancelled run (`🌲️process-tree`, `🧹️containment`) are not told apart: the tree of a run is whatever descends from it, and a service started by that run descends from it.

### Where the two complaints come from (hypotheses to prove by the first failing tests)

1. Kill on promotion: (a) `stop` or a restart path signals a service that still has clients, (b) the handover plan treats "connected but between requests" as idle, (c) the drain cut (`drainCutDueV1`) fires on a stall or a grace although a consumer awaits, (d) a snapshot still named by a live run is removed by the budget enforcement of the promotion.
2. A run's cancel killed its service: a service spawned by a run is a descendant of the run, so the run's tree kill reaches it.

### The rule

1. **Generation is pinned at run start.** A run reads the current generation exactly once (snapshot digest and the endpoint of that generation's service) and carries it in its record and its envelope. Promotion never changes the generation of a started run. New runs resolve "current" at their own start.
2. **Promotion signals nothing.** It writes the pointer and appends to `promotions.jsonl`. Nothing is killed, stopped or restarted by it.
3. **A generation is leased, not guessed.** A snapshot is referenced by its live runs (run records that name it) and by its service clients. Garbage collection and the budget keep every referenced snapshot, whatever `keepPrevious` and `quietMilliseconds` say; an unreferenced one is removed only after it was quiet.
4. **A service of an old generation ends only when it has no clients left.** Clients are connections (idle or not) plus plans in flight. The verdict per service is: `retain` (it is the wanted generation), `drain` (superseded and `clients > 0` or `inFlight > 0`: refuse new connections, keep serving existing ones), `stop` (superseded and `clients = 0` and `inFlight = 0`). Only a service that made no original progress for `drainStallMilliseconds` while it has clients is reported stuck; it is never cut by promotion alone, and a cut hands the plan over instead of dropping it.
5. **New runs meet the new generation.** The new service starts first; a new run connects to the wanted generation; an old one keeps its old connection.
6. **A service is owned by the host, not by the run that started it.** The spawn is detached from the run: own session or process group (`setsid`, a Windows job object that is not the run's), stdio not inherited, `unref`, and no owner tag of the run. The service record carries `ownerKind: "service"`.
7. **Cancellation ends only the run's own process tree.** The kill scope of a run is its descendants that carry the run's owner tag and are not `ownerKind: "service"`. Cancelling a run also sends the service a `cancel` frame (already in the protocol) for that run's requests and closes its connection; it never signals the service. Unreadable process table means unknown scope: kill the recorded root pid only, say so in both languages (see FWC's `unknown` rule).
8. **Explicit `stop` is the only SIGTERM on a service.** `repo service host stop` refuses while clients exist unless `--force` is given, naming the clients (run ids) in both languages.

### Pure decisions (schema first, two implementations)

Schema `🧬️schema/🔣️.json` of the new module `B/🏡️resident/🛡️drain` (name to be confirmed with the owner of `🏠️machine-daemon`), with fixtures shared by TS and Rust:

- `drainVerdictV1({wanted, services: [{generation, clients, inFlight, stalledMs}], stallMs}) -> [{generation, action: retain|drain|stop, reason}]`.
- `runGenerationV1({current, started}) -> generation`: pins the first answer; pure over an injected read.
- `killScopeV1({runId, table: [{pid, ppid, owner, kind}]}) -> {pids: [...], unknown: bool}`: descendants of the run's root with the run's tag and not `kind = service`.
- `retainedGenerationsV1({snapshots, runs, clients, keepPrevious}) -> {keep, remove}`: referenced snapshots are always kept.
- Texts en and de in the existing `📖️texts` catalogue style, no default language.

### Test plan (test first; each pure decision has one language-agnostic fixture file read by TS and Rust)

TS (bun) and Rust twin (crate that owns the process tree / machine daemon; to be located when the lane opens):

1. Fixture vectors for each decision above, including the two complaints as vectors: (a) a run between two requests keeps its old service (`drain`, not `stop`), (b) the service a run spawned is not in that run's kill scope.
2. Real processes (third-party oracle = `ps`): spawn a run-like parent that spawns a detached service child; cancel the run; assert the service pid is alive and the run's other children are dead. Same with the service started by run A and used by run B.
3. Promotion race: start run R on generation 1, promote to generation 2 while R is mid-request, assert R finishes on generation 1, a new run R2 gets generation 2, generation 1 ends only after R ends (virtual clock port, no wall-clock waits; marker plus controlled release, as CLN and DET did elsewhere).
4. Budget: a promotion under a tight budget keeps a snapshot that a live run names.
5. Negative controls: the current `planDaemonHandoverV1` (inFlight only) must fail vector (a); a run-tree kill by descendant only must fail vector (b).

### Open points to verify when edits are allowed

- Which module sends the SIGTERM the workers saw (`stop`, the sidecar restart path, or the drain cut). The first failing real-process test names it; do not guess.
- Windows and Linux spellings of "detached from the run" (job object, `setsid`, `CREATE_NEW_PROCESS_GROUP`); one port, three adapters.
- Whether `planDaemonHandoverV1` or the new module owns the verdict (prefer extending the existing one so there is one copy).

## Deutsch

### Regel in Kürze

1. Die Generation wird beim Start eines Laufs einmal festgelegt und gilt bis zu seinem Ende; neue Läufe bekommen die dann aktuelle.
2. Eine Beförderung sendet kein Signal; sie schreibt nur den Zeiger.
3. Ein Schnappschuss, den ein lebender Lauf oder ein Client eines Dienstes nennt, wird nie entfernt.
4. Ein Dienst einer alten Generation endet erst, wenn er keine Clients (auch keine ruhenden Verbindungen) und keine laufenden Pläne mehr hat; bis dahin `drain`: keine neuen Verbindungen, bestehende werden bedient. Eine Beförderung allein schneidet nie einen Plan ab.
5. Ein neuer Dienst startet zuerst; neue Läufe verbinden sich mit ihm, alte behalten ihre Verbindung.
6. Ein Dienst gehört dem Host, nicht dem Lauf, der ihn gestartet hat: eigene Sitzung bzw. Prozessgruppe, keine geerbten Ströme, `unref`, Eigentümerart `service`.
7. Der Abbruch eines Laufs beendet nur dessen eigenen Prozessbaum (Nachkommen mit dem Kennzeichen des Laufs, nie Dienste); der Dienst bekommt nur einen `cancel`-Rahmen. Ist die Prozesstabelle unlesbar, ist der Umfang unbekannt: nur der aufgezeichnete Wurzelprozess wird beendet, und das wird in beiden Sprachen gesagt.
8. Nur `repo service host stop` sendet SIGTERM an einen Dienst und verweigert das, solange Clients existieren, außer mit `--force`; die Clients (Lauf-IDs) werden in beiden Sprachen genannt.

Tests: zuerst, mit gemeinsamen sprachunabhängigen Vektoren für TS und Rust, echten Prozessen gegen `ps` als Gegenprobe, einer Beförderung mitten in einer Anfrage ohne Wanduhr-Wartezeiten, und Negativkontrollen gegen den heutigen `planDaemonHandoverV1`.
