# 🌐️ Staffage Website Verification (2026-11-29 00:30, Coordinator of `26/11/22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS`)

**Earlier blocker.** The site could not start in this ticket's earlier session, because capacity admission was short of memory. The memory work since then has removed that block:
- `26/11/27/PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES`: elastic reservations and a warden that sees the whole machine.

**Earlier evidence:**
- **Linux:** a release build plus a 62 of 62 Chromium smoke test (`☀️22/…/linux-s1-site.md`).
- **Browser check of 2026-11-23** (`☀️22/…/browser-check.md`): overview, detail, 3D stage, thermal view and collections load without console errors.
- **Superseding tickets:** `☀️17/STAFFAGE-WEBSITE-CDN-REDEPLOY-READINESS` and `☀️20/OPTIMIZE-STAFFAGE-AND-ARCHITECTURE-COURSE-FOR-PHONES`, both closed.

**Today, on the final code** (launch configuration `staffage-site-native`, port 6072):

| Page | Result |
| --- | --- |
| `#/` overview | Loads; 375 authored, 0 planned, in all nine categories; the relative-scale line is drawn |
| `#/vegetation/european-beech` (remodelled 2026-11-27) | Detail page loads: 29.60 m, side elevation 1:100, clip `wind-sway` playing, analytics |
| `#/vegetation/european-beech?vp=model` | 3D model builds with a progress bar and Cancel (tessellation, then feature edges) and draws the dark line crown |
| Console | No errors on any page. The only reloads were Vite hot updates from other agents editing UI files |

**Not repeated today:** the release build and the full React suite. The staffage suites of today's closing round, 128 suites with 4,798 tests green, include the site and React-facing tests; see `☀️22/…/🏁️closing-final.md`.

**Carried over (2026-11-29).** This folder was never a registered ticket, because it has no `🎫️ticket.json`. The work is finished and closed in `26/11/29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END`, which has typecheck, the full React suite (394 passed), the release build (375 modules, 0 findings) and the browser smoke of the release build; see `☀️29/…/🌐️site-e2e.md`.
