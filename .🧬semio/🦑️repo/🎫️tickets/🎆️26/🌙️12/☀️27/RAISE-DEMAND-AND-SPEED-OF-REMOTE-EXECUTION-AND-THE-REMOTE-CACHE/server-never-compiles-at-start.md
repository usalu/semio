# A session's server never compiles at its start (design, 28 December; no code)

**Today.** `🌉️mcp/🟦️.ts:283` puts the build target on the list at every start (unless `SEMIO_OS_MCP_BIN`); `📦️binary/🟦️.ts:101-103` runs `repo run @semio-tech/framework-os-mcp-rs:build`. A miss compiles.

**Start, new order** (stage on the poll stage, after the light front):
1. Serve at once with the last program the machine has (`published/<manifest>/prototype`).
2. In the background ask ONE question: is the finished result of this task there, by its task key, local or shared? Only with the sealed graph that exists (`graph_policy=current`); none = miss. Computing the key must never plan the graph anew.
3. Hit: restore; the poll of the published program swaps it in. Miss: an exit code of its own and one line. Cargo is never started. No "restore only" mode in `repo run`, nothing in the compiler wrapper.

**Key without the toolchain? (read: `project.json`, `nx.json`)** Yes: inputs are source files, platform+arch, the Bun version, `SEMIO_BUILD_MODE` and a `digest-generated` script. No `rustc`. Two cautions: I found no `rust-toolchain.toml` among these inputs (ask lean-builds whether a toolchain change changes the key), and `digest-generated` reads generated files a fresh machine may not have yet (then: miss). That nx hashes without running dependencies is its documented behaviour, not verified here.

**Does the catalogue step compile? (read: `📽️projection/🟦️.ts`, the publication script)** No. `GenerateScript` renders from tracked sources; both of its prerequisites are TypeScript. It withholds plugins that need re-describing instead of building them.

**Newest program of ANY text, without a walk: it exists.** The cache has task slots (project, target, configuration, platform; `🪢️nx-slots`), registered after each run; `GET /v1/slots/<slot>` lists keys newest first, at most 16, from the index. To verify: that this list returns nx entries and not only action results (its comment says the latter). The task's nx output is only the store receipt; the program comes back through the receipt's fleet content, so an evicted payload is a miss.

**Fit of an older program with the catalogue: nothing assures it today.** The catalogue is rendered from the local text. Smallest addition: the publisher's receipt also names the catalogue pair (`🦀️catalog.json`, `🔌️plugins.json`) as content; a restore brings both and the server serves only a pair. A component model asked for later is built from current sources and may not fit an older program: refuse it and say so.

**First day of a new Mac** (empty store, nothing in the shared cache for its text):
- Slot holds an older program:
  - EN `[semio-os-mcp] serving a program built {time} on {machine} from older sources; yours is not built yet`
  - DE `[semio-os-mcp] es läuft ein Programm, das {time} auf {machine} aus älteren Quellen gebaut wurde; deines ist noch nicht gebaut`
- Nothing anywhere: the server answers, tool lists are empty, a call returns:
  - EN `There is no server program on this machine yet and none in the shared cache. It is built for everyone after a landing; this session takes it by itself when it appears.`
  - DE `Auf diesem Rechner gibt es noch kein Serverprogramm und im gemeinsamen Cache auch keines. Es wird nach einer Landung für alle gebaut; diese Sitzung übernimmt es von selbst, sobald es da ist.`
- Cache unreachable:
  - EN `[semio-os-mcp] the shared cache cannot be reached; going on with what is here`
  - DE `[semio-os-mcp] der gemeinsame Cache ist nicht erreichbar; es geht mit dem Vorhandenen weiter`
- Its exact program arrives:
  - EN `[semio-os-mcp] serving an updated publication` (the line of today)
  - DE `[semio-os-mcp] eine neuere Veröffentlichung wird ausgeliefert`

**Who builds, once for all.** Not a session's server. Proposal: the landing step on the hub asks the fleet scheduler for one build per platform (darwin-arm64, linux-x64, windows-x64), at most one running and one remembered per platform, so a day of frequent landings builds the newest text and skips the rest. A hit needs no build. Owner to agree: lean-builds.

**Open, in order:** slot listing for nx entries; catalogue in the receipt; toolchain in the key; a way to get a task key from the sealed graph alone.
