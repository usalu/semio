ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H165/stage (gate check pending (train); land order: 1. /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H142/stage-worker, 2. /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H150/stage is independent, 3. this stage AFTER H142 stage-worker is live: bases of the two worker files are H142's output digests, the other four bases equal live at 18:xx)

# H165: remote catalogue operation port
Deutsch: H165: Port für entfernte Katalog-Operationen. Kurzfassung: dieselbe Scheduler-Aktion wie der Checkout-Test (`@checkout-test:v1`, unterschieden durch `kind: operation`), Katalog markiert erlaubte Operationen mit `remote`, typisierte Argumente, typisierte zweisprachige Faults, Abbruch beendet den Prozessbaum, versiegelte Generationen werden per Digest übernommen.

## Design (generalises, no second mechanism)
- Request/Result schema: `🚀️offload/🛰️remote-operation/🧬️schema` (Request id+typed arguments, target worker|any(capability,headroom), budget, optional overlay = H142 OverlayEntry list; Result with tails, structured result, Fault en/de, Adoption head; Running/Spawned records). Travels as `checkout-test/request.json`; the worker dispatches in `createCheckoutTestsV1.begin` on `kind`.
- Authorisation: catalogue field `remote` (schema `Remote`, per operation or subcommand) marks allowed ops: graph, tools setup/verify, doctor (+--fix), leases status, cache gc, typecheck, test-file, fleet clean. Worker builds argv ONLY from the catalogue (flag/choice/token/words/paths/names kinds); anything else = typed `refused-operation`/`refused-argument`. Transport auth = the fleet token of the existing offload session (no extra token).
- Worker: capability, Ready, replica cut and overlay bases, memory headroom (free MB >= budget + 1024) -> refuse (next machine); output streamed through the existing chunk stream; progress (done/total, rate, eta) parsed; pids recorded (`.cache/f/remote-operations`), watchdog operation begun/ended, cancel/timeout stops the group of the recorded pid (SIGTERM, SIGKILL) and removes records; result on stdout.
- Requester: `runRemoteOperationV1` (+ pure `selectRemoteWorkersV1`), CLI `repo fleet run --on <worker|any> [--capability --headroom --memory --seconds] <operation> [args]`, `repo fleet clean <name>...` (store-safe removal below the overlay base; refuses links, the checkout, machine store), running ops recorded and printed by `repo fleet status` (text mode).
- Adopt by digest: verified what exists: `restoreExpectedWholeGenerationV1` pins a complete head by manifest digest, but only the head-adoption lane used it, only on small hosts, with a head it picked itself. Added `adoptHeadByDigestV1` and `publishedHeadV1` to the sidecar adoption module (same scope, grant, receipt) and `🧲️adopt` (worker answers the head, requester restores exactly it; changed/absent/busy = typed fault `adoption`).

## Proof (idle workers, slot taken, released, proof folder deleted)
New tests 14/14 pass (g1-m12), incl. e2e through fake scheduler + real worker executor + real child processes (cancel kills parent and grandchild), Python oracle for schema+argv resolution, checkout-test tests 26/26 still pass with the worker edits (g1-m11). NOT run: real `repo typecheck` of the stage, help-snapshot / operations tests (catalogue gained `remote` fields; help text unchanged, `fleet run/clean` are not in catalogue help), fleet-status tests.

## Not done / honest limits
- Operations `leases reclaim` and `role restart` do not exist as CLI verbs; not offered (doctor --fix covers stale lease rows).
- `repo fleet status --json`/detail do not show running operations (closed report schema); text mode does. MCP tool not added (Go surface schema untouched).
- Headroom/capability of a worker are decided by the worker (candidates carry none from readiness records); `graph` capability = host RAM >= 15000 MB; headroom uses os.freemem (conservative on macOS).
- Production worker publish relies on the graph read itself publishing to the fleet store; `publishedHeadV1` then names it. Untested live. Executor edit: three optional hooks (onSpawn/onOutput/onEnd) in the remote-execution worker.
- Budget memory is admission only, not enforced.

## Commands (after landing + worker agents reloaded)
- Whole graph read on a worker, sealed generation adopted here: `repo fleet run --on any graph --graph-policy=fresh` (or `--on g1-m06`; add `--seconds 28800`).
- tools setup on m04: `repo fleet run --on g1-m04 tools setup all` (tools stage, 2 GB headroom needed).
- Remove clones: for w in g1-m02 g1-m10 g1-m11 g1-m12 g1-m13 g1-m15; do repo fleet run --on $w fleet clean hpilot hheap hw3 hw8; done
