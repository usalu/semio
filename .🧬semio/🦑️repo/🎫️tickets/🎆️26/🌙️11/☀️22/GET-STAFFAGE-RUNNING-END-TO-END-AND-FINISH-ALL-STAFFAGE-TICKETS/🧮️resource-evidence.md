# 🧮️ Resource Evidence (2026-11-29, Coordinator)

**Source:** every `Agent` tool call in this session's transcript (`34a603ec-…jsonl`), grouped by model and with duplicate retries removed. The coordinator ran on Opus 5.5.

## Fable: modelling (8 lanes)

| Start (UTC) | Lane |
| --- | --- |
| 11-26 23:21 | CL-T1: plant and human triangle fixes (29 assets) |
| 11-26 23:21 | CL-T2: object and component fixes (30 assets) |
| 11-27 01:50 | CL-T3: animals and GLB leftovers |
| 11-27 07:26 | CL-B: venetian blind bounds |
| 11-27 11:01 | CL-P: pregnant-person loft watertight |
| 11-27 13:04 | CL-T4: remodel the beech and two humans |
| 11-27 20:44 | CL-T5: remodel three heavy tree crowns |
| 11-28 00:22 | CL-T6: english-oak GLB trim |

## Sonnet: medium to high complexity execution (22 lanes)

- **Shared code:**
  - CX-ID, CX-FBX, CX-GLB, CL-CH (11-26 23:21);
  - CX-Q (11-27 01:50), CX-FLOW (07:21), CX-PM (11:22), CX-JSON (13:04).
- **Capacity:** CAP-GP (11-27 00:30), CAP-REDS (22:58).
- **Memory:** MEM-GUARD, MEM-CARVE (11-27 17:06), MEM-ADMIT (22:18), MC-LEAK (11-28 13:11).
- **Workers:** GEN-LOCAL (11-28 10:56), READY-LIVE (11:17), READY-FAST (12:17).
- **Closing:**
  - MORPH-FIN, SITE-FIN (11-28 23:38);
  - MORPH-REST (11-29 02:21), PRES-REDS (03:11), ORACLE-FIX (03:51).

## Haiku: read-only and low complexity (3 lanes)

- KH: fill the multiview handoff (11-26 23:22).
- CX-SU: run the 8 remaining suites (11-27 07:24).
- AUDIT-ENERGY: staffage relevance audit (11-29 03:51), written to `🔎️energy-ticket-staffage-audit.md`.

## Shared work fleet: `repo fleet status`, 2026-11-29

- **Workers:** 13 enrolled. 8 are ready and 5 working; 2 are offline (g1-m01, g1-m16) and 2 absent (g1-m09, g1-server).
- **Activity over 24 h:**
  - 204,003 compile units built;
  - 7,750 units restored from the fleet;
  - 2,610,057 remote CAS hits against 1,512,413 misses.
- **Offload of this machine's actions:**
  - 52 actions sent out, of which 46 fell back to local and 5 were refused.
  - The main reasons not to offload were `local-slot` (8,783), `cheap` (1,101) and `not-portable` (331).
  - Tests and staffage suites are not portable offload units. Following the goal's fallback rule, they ran natively under `repo capacity run`, with up to 3 suite lanes and 36 model-catalog shards in the queue.

## Tickets

- **Original website folder:** `☀️05/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` has no `🎫️ticket.json`, so `ticket_close` answers "ticket not found". It was never a registered ticket.
  - Its work was carried over to the registered ticket `☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END`, which is closed and has the release build, the full React suite and the browser smoke.
  - `☀️05/…/🌐️verification-2026-11-29.md` points there.
- **Energy-videos ticket:** `☀️13/APPLY-REVIEW-FEEDBACK-TO-ENERGY-VIDEOS-AND-RENDER-FINALS` is not a staffage ticket (`🔎️energy-ticket-staffage-audit.md`).
  - Its open items are a voice track that needs a speech key, English finals, and refactorings.
  - It stays open for its own owner. Closing it without that work would be a false close.
