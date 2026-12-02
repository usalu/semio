ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H385/stage (STAGED, check pending: the lander checks it; land after the warden chain, `--rebase` merges the small hunks)

# H385 - decision ledger, sub-agent identity, scratch per agent

## What the stage does (34 files, 21 live bases, 13 new)
1. Decision ledger (`🏃️process/📒️decision-ledger`): schema-first (rules table with en/de text, closed row schema), `appendDecisionV1` (never throws, folds repeats inside 60 s per rule/victim/signal/subject, rotates at 4 MiB, one atomic append below 3.5 KB, no write under NODE_ENV=test without a directory), `readDecisionsV1`, bilingual `renderDecisionV1`. Lives in `<host-capacity dir>/decisions/ledger.jsonl` (per machine, all checkouts). `repo capacity ledger [--pid --rule --source --action --since --limit --json]`.
2. Wired sites: termination funnel (every owned tree stop incl. reaper, capacity run interrupt/preempt, gate preempt), reaper sentinel (`reaper.parent-ended`/`stop-requested`), warden loop (pause/resume/kill by reason, `warden.hold` at the gate and at `awaitHostWardenCalmV1`), capacity gate (`gate.hold.<reason>` once per reason change, `gate.decline.<code>`), orphan self-stop, lease reclaim of stuck holders, job limiter memory breach, offload decline (`never`, `final-wait`).
3. Sub-agent identity: `SEMIO_AGENT_SCOPE` (or `repo session open|scratch --subagent=<name>`) qualifies the client identity: agent `abc.sub1`, origin `scope`, own session address, so waiter fairness and the session cap of the gate (keyed by session address) apply per sub-agent. Inherited through the environment like the grant token; the inherited parent address never overrides the scope.
4. Scratch: `repo session scratch [--subagent=<name>] [--json]` prints and creates the private temp root of the agent identity (released with its session).

## Deviations
- `repo session scratch`, not `repo agent scratch`: a new top-level operation fans out into CLI entrypoint and MCP fixtures; `session` is the identity operation. Flag is `--subagent` because `--scope` belongs to `dependencies`.
- Not wired (open): disk-watermark reclaim cancel, cache-gc/sweepers (they delete files, they signal no process), scheduler `run` forward (goes through the termination funnel only when it uses it).

## Proof
- On the private overlay (clone of live + stage, `bun test`): decision-ledger tests 10/10, termination ledger 6/6 (real children, reaper with SIGKILLed parent), warden ledger 5/5 (mounted loop), gate ledger 4/4 (mounted gate), lease ledger 1/1, agent-sessions core 16 pass (incl. scope vectors with the Python oracle and fairness), existing termination suite 22 pass.
- Never run outside `land check`: job-limits/offload/session-command tests (need the repo product tree).

## Gate check (one run, 14:27-15:10, before the 15:40 stop)
Run 1 of `repo land check` (clone overlay, SEMIO_LAND_CACHE): debug-lines, dangling-imports, limits, suite-law passed. Typecheck failed with 4 errors, tests failed with 2: all six were repaired in the stage afterwards (warden test cast, ledger actions index cast, offload memo-root test literal types (a live-red file, staged with a cast), help snapshot regenerated for `capacity ledger`/`session scratch`/shared `--limit` text, scratch test path assertion). The repaired stage was NOT re-checked: the second run waited for a land slot and was stopped at 15:40 by the coordinator rule. Every test file of the stage that ran in run 1 passed except those two.
