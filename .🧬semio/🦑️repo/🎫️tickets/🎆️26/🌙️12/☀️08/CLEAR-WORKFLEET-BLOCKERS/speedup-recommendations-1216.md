# 🚀 Long-term development-speed recommendations (from 14–16 Dec)

The order is by hours saved per day across the fleet. Each item names the evidence from this ticket.

1. **Replica writes are compare-and-swap, with no holder reasserts.**
   - Today a revert loses to three holders' reasserts, and half-reverted file pairs broke flight 88: daemon E0061.
   - The fix is that a base-is-head put is never held, the echo verdict refuses reasserts, and a version journal can undo overwrites (WRV 89a–89d).
2. **Land multi-file edits atomically.**
   - Half-landed edits caused many of the reds:
     - the tool-registry row landed before its enum;
     - Cargo.toml changed without its code;
     - a schema changed before its readers.
   - The replica should apply an agent's edit set as one unit, or `repo` should hold a save that breaks `cargo check` or graph reads of its dependants.
3. **Capture once per flight.** The build child took its own second snapshot 35 min after the flight's capture and saw a different tree. One sealed source per flight, used by every stage, removes that whole class.
4. **Never rebuild per worker after a landing.**
   - The lander publishes a signed binary per platform, and workers adopt it (FWC).
   - Without this, every landing takes the fleet offline for about an hour, and 16 GB machines get cancelled by the memory warden.
5. **Waiting is not work.**
   - Budgets such as the 600 s typecheck plan and the stall watchdog must not count waits for promotions or resources as active time.
   - Heartbeats are not progress.
   - Every wait names its holder and reason in en and de. This is the CRT item 2 and CLN watchdog fixes.
6. **Priority by program, not by tree.** Only compilers and linkers run in the background class. Today the door and the build child starved at PRI 4.
7. **Deadlock-free resource loops.** These had to be broken by hand:
   - Disk full stops the store, which stops offload, which raises local load, which starves gc, so the disk stays full.
   - A stale binary makes cargo refuse; the auto-reinstall then hangs on capture, and a 900 s debounce blocks the retry.
   - Each such loop needs a rule that a remedy (gc below the reserve, reinstall) gets priority admission, and a law test that the remedy itself is never refused for lack of the resource it frees.
8. **One memory model, and leases for idle grants.**
   - The gate admits what the warden then kills.
   - Idle dev servers and journeys hold 1.5 GB each for hours.
   - Small ungranted processes get killed first.
9. **One in-use registry and one disk arbiter.** These would replace four floors and collectors that delete live work (HER).
10. **Fast refusal before booking.**
    - Validate names and arguments, and check that a request can fit beside the reserve, before waiting for a graph or capacity.
    - One example: a 29-minute wait for an unknown target.
11. **Tests are causal and hermetic by construction.**
    - Injected clocks, ready lines instead of sleeps, no source-text tests, policy-derived expectations, and no bare `bun test` without the preload.
    - A zero-tests run is a failure.
    - Orphaned test files fail a registration law (1,076 Rust files today).
12. **Unknown text keys never crash a service.** An enum-to-text completeness law covers both twins (LIV).
13. **Fleet fallback and reachability.**
    - When no worker is ready, run locally with a reason.
    - `why-not-ready` shows each worker's first blocker.
    - Signed mesh roster entries and self-healing gates (SSH).
    - Old boots need one local command each, and then never again.
14. **Load discipline for agents.**
    - Allow one heavy job per agent.
    - No whole-tree `grep -r` or `git status`/`diff` over a 360k-file repo.
    - `repo capacity` should expose "safe parallel slots" so coordinators saturate without starving the critical path.
    - Yesterday load reached 170 with fewer than 5 compilers running.
15. **Capture rule for flights.** Nothing uncompiled enters the live tree while a flight is pending. Drafts live in the ticket, and a draft is applied only together with its `repo cargo check`.
