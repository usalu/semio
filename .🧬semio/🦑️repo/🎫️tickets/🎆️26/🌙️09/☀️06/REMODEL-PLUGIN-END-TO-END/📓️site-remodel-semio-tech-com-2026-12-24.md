# 🌐️ Static site for remodel.semio-tech.com (2026-12-24)

Target: `/Users/ueli/Documents/remodel.semio-tech.com` (branch `⛳️wip`, the user commits and deploys). Files only, no server, one person (no Hub).

## Steps (repo root, T = this folder)
1. Component: `sh T/🐍️browser-build-2.sh` (about 70 minutes, holds the build lock).
2. Build tree patches, all idempotent: `python3 -I T/<script> ~/.rb/pg` for `🐍️site-build-pg.py`, `🐍️operation-owner-fix.py`, `🐍️still-preparation-fix.py`.
3. Bundle: `sh T/🐍️site-build.sh` (10 s) → `🗑️generated/site`.
4. Publish: `python3 -I T/🐍️site-publish.py T/🗑️generated/site ~/Documents/remodel.semio-tech.com`.
5. Test: `sh T/🐍️site-journey.sh` (about 30 minutes, serves the folder like GitHub Pages).

## Defects found on the finished site and fixed (live and build tree)
| Defect | Cause | Fix |
|---|---|---|
| Photo import stops part-way without a message ("35 of 36", "2 of 36") | The first page of an operation that an earlier command started (a panel click, rejected as `interactive-job.stale`) was adopted by the running import command, which failed | `noteStartedOperationV1`: an operation whose handle a command already answered with is never adopted by a later one; its fault settles its own waiter, which retries |
| Photos from 24 MP slow, from 48 MP never in | The whole file crossed in 32 KiB pieces and was shrunk in the guest | The browser scales to the size the app declares, keeps EXIF/XMP, stays below 900 kB; depth, mask, 16-bit and transparent pictures are untouched |

Import time of one photo with two small ones: 4.6 MB 9.7 s → 1.6 s, 11 MB 21.1 s → 1.6 s, 15.6 MB (48 MP) never → 1.6 s, 26.7 MB PNG never → 1.6 s.

## Not done
- `fault-notices.test.ts` runs only against live's newer module; the new rule has its own test file (3 of 3).
- Frames preview limit: a stored picture of almost exactly 1 MiB exceeds `max_items` 4097 of a surface; new photos stay below it, the limit itself is unchanged.

## Current staging procedure, December 27

`🐍️site-publish.py` now stages the build in a plain candidate directory under the ticket generated folder. The Pages checkout is updated only by `📜️install-remodel-pages.ts` after exact asset and browser verification. Use `🐍️release-build-1226.sh` and `🐍️release-verify-1226.sh` to produce the audited build and its verification marker. Eight staging tests passed, including the seven-case filesystem scope fixture and refusal to change an existing repository page. The independent `pathe` path oracle agreed with all seven fixture cases. The new refusal test reproduced a direct write before the fix.

The static-site build now invokes the pinned Vite project with `repo tools exec --cwd=… bun`, using the normal registered tool reservation. A read-only release configuration probe loaded the retained Remodel configuration, returned the physical retained renderer as its root, and selected `semio-production-browser-artifacts`. The registered CLI also reported Vite 7.3.7 from that directory. The private launcher bootstrap for the older renderer refused its foreign dependency namespace and was not used. No full new Vite bundle has run yet. [Configuration proof](🗑️generated/release-1226/retained-pages-registered-vite-proof.log).
