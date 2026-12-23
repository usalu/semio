# From the hub in `~/.rb/rm` to a running two-person acceptance, 2026-12-23

Extends `📓️hub-acceptance-run-2026-12-22.md` (packages `space,remodel`, four commands). Read and static checks only.

## State

| Item | State |
| --- | --- |
| Hub Rust, lib and bin | checks in `rm`; `~/.rb/pg/🌎️hub` has no Rust difference from `rm` |
| Hub test targets and laws `referenced_payloads`, `check_in` | not compiled to the end, no law run; queued |
| Release `os-hub` | does not exist |
| `space` descriptor | refused in `pg` and live: `trusted generation execution protocol is unsupported` (`🐍️hub-preflight-copy.ts`) |
| Journey media inputs | present in `pg` |
| `remodel` component | release build of the cut exists; the one being built now replaces it |
| Hub crates near the source admission limit (262144 B, 32 files) | none above 95 % in `pg` (walk of `#[path]` mounts, an approximation of the admission) |
| MCP host memory grant, remodel Hub composition law | not compiled (`📓️final-cut-2026-12-23.md`) |

## Missing, in order

1. Laws green (needs the test target; MCP plugin runtime may show further errors once `--tests` gets past it).
2. Source freeze in `~/.rb/pg`; it already has `rm`'s Hub Rust.
3. `components describe space --profile release --facet browser` (30-60 min guess).
4. Release `os-hub`: `SEMIO_DISK_FLOOR_GB=<floor> sh T/🐍️build-os-hub.sh` (builds from `pg`, one job; 20-45 min guess, never completed once).
5. `dev hub http://127.0.0.1:8787 --packages space,remodel --test-people`: trusted catalogue rebuilds `space` and `remodel` from its own snapshot (15-60 min with unit-cache hits, up to 3 h without).
6. `dev playground remodel-hub react release --serve-existing`; not verified that it serves from describe's modules, fallback `activate remodel-hub react release`.
7. `browser-acceptance … --journey edit --admin-capability <dataRoot>/admin-capability.json`.

Never exercised: credential seeding, sign-in, space creation and sharing, the creation catalogue offering `3d.remodeling`, edit witness, undo, viewer role, cold reopen.

## Space for the release build

| Consumer | Size | Kind |
| --- | --- | --- |
| Hub source snapshot | 1.8-2.2 GB | measured |
| `os-hub` release units | 4-8 GB | guess |
| `space` describe | 2-5 GB | guess |
| trusted catalogue, fresh per package | up to 15-25 GB without reuse | guess |

Deleting `T/🗑️generated/b` frees about 13 GB (measured), giving about 20 GB free. That covers steps 3 and 4 under a low floor, not under the script's default floor of 14 GB, and not step 5 without unit-cache reuse. `/Volumes/SemioBuild/cut-state` (about 5 GB) needs a person. Run the laws before the test folder is deleted, or they compile from zero.

## Not needed by the journey

Referenced payloads: `📸️remodel` sends none, so this work is not on the acceptance path.
