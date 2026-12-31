# 📌 Open points of lean-builds (30 December 2026)

Things found on the way that nobody is working on. Each stands by itself.

1. **A restored backup or a copied checkout is not told from a machine that returns.** Found by reading while thinking about forgetting deletions; it exists TODAY, without any forgetting. Page: `forgetting-deletions-proposal-2026-12-30.md`.
2. **A server grown past its admission may lose its protection as an idle service.** Inferred, not shown. The MCP servers on m02 and m06 use more than they were admitted with; the memory guard may then treat them like any other program over its booking. For whoever takes it: a test in which a service admitted with 323 MB holds 550 MB and is idle, and the guard reaches the level at which it ends idle programs; expected: it is still judged as an idle service. Cure proposed: the reservation may follow use + 128 MB above the admitted amount. Page: `service-bookings-2026-12-30.md`.
3. **A background read of the graph has no cancel.** Neither `scheduler cancel` nor the graph server ends it on request; it ends by its own limits, after 12 hours at most. Wanted as a small stage: with progress shown, and a test that records stay and open projects are withdrawn from the fleet. Page: `graph-pace-2026-12-30.md`.
4. **The installed `repo` falls back to its built-in policy without a word** when a check of the checkout's schema fails (read, not seen). It should say so loudly. Wish for the native program, together with: publish the waiter's own floor and reason. Page: `a-call-that-fits-does-not-start-2026-12-30.md`.
5. **Every start of the MCP server `semio` stages two targets** (catalogue and native program). How often that builds is published nowhere. Page: `mcp-light-front-r2-2026-12-30.md`.
6. **`fingerprint-guard.test.ts` is red on live** (outcome error instead of ok). Not caused by any stage of this session.
7. **`capacity run` reads a fingerprint of its inputs that nobody used:** 0 of 632 runs joined on 30 December on the hub. Default to be turned round; approved, last in the row. Page: `joined-runs-2026-12-30.txt`.

## Added on 31 December, 01:45 (by word of the main session: leave the rule, keep the point)

**A quiet program that wakes works without a booking.** A holder gives its own booking back when it holds at most 512 MB for ten minutes, has no child process for two minutes and uses less than a tenth of a core (`memory.idle` in the policy; `🎫️gate/🟦️.ts:776`, `reclaimHostGrantV1`). Its output says so. If it takes up large work again afterwards, that work is not booked, and others may be admitted into the same memory. Services are exempt. No real case is known, none was looked for. To close it: the holder asks for a new booking when it wakes; a stage of its own.

**The test of that rule failed by chance; mended.** `🧪️tests/💤️idle-grant/🟦️.ts`, "the holder writes the clocks of a low grant …": by hand 29 of 430 rounds red on the present text (4 of 60, 5 of 55, 8 of 120, 10 of 150, 2 of 45; the third and fourth series carried a first mend that had no effect). The test simulates a holder that is always busy, by a CPU clock tied to the time. But the heartbeat reads the time BEFORE it looks for child processes and the CPU AFTER; between beats of 20 ms that gap can swallow nearly the whole interval (seen: 72 ms by the one, 3 ms by the other), the holder looks idle and gives its booking back. At the real 15 s between beats the gap does not matter. Mend: the test's clock grows by the call instead of the time; 150 of 150 rounds green at a load of about 55. Stage `idle-grant-test-has-its-own-cpu-clock-stage`, 1 file, `3ce2a4f8270187eb831939eb9098c5e6724e2fc3710114273a0f8347d2a053f5`.

## Installed-repo test on g1-m18: NOT RUN (31 December, 02:49)

Neither green nor red. The last of the three tries allowed for the night ended with exit 2 before the test started: g1-m18 accepted the job and then declined it as `replica-behind` (about 20 KB of the hub's journal and 400 bytes of g1-m03's missing).

- "0 changes waiting" is only what the machine has published itself; what the hub has written since is not in it.
- The worker waits about 8 s for the cut of the requester; its last sync round took 22 s. By the word of remote-cache-exec only operations on the replica pass that wait (`awaitCheckoutRevisionV1`: test-file, type check), compile units do not.
- Before a next try: compare the hub's own journal position with the one the machine has published, and wait until it has caught up. Noted by remote-cache-exec.
- At 02:49:21, ten seconds after the job had ended, the machine reported memory danger. At 02:49:11 it had 4,221 MB available. Whether the two belong together is not known.
- Log: `~/.local/share/semio/rce-logs/20261231/m18-installed.log.out`
