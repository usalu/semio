# 🔌️ Mesh without the machine, service state `unknown` (ab80760a, 23 Dec, second cut)

`sh apply.sh` checks, `sh apply.sh --apply` writes. Cut on top of the live `mount-unknown` and `holder-shared-mesh-2` (re-cut of 23 Dec). Gate version 42. It replaces the first cut; for sync-ready to read before it is applied. Nothing was applied to the live tree.

## One port

Every machine program of the mesh goes through `🔌️commands` (`meshCommandV1`, `meshMountTableV1` = the port run judged by `judgeMountTableV1`). `🧽️reclaim`, `🧹️build-outputs`, `🚨️emergency`, `🫀️holder`, `🧺️lost`, `🔭️census` and `meshImagePortsV1` are moved over. A law test names the only other starters: the mesh's and the census' own children, and the generated bundles `🛡️detach`, `🔎️holder-census`, `🗻️mount-table`.

## Test stand-in

An unknown scenario name, a preload without the variable and a program the scenario does not answer all stop with an error. Nothing falls through to a real program.

## `run` callers on no answer (`answered: false` plus reason)

| Caller | On no answer |
| --- | --- |
| `meshLaunchdJobV1` (`launchctl print`) | `unknown`; only exit 113 means `missing` |
| `systemctl show`, `schtasks /Query` | `unknown` |
| install | notice `mesh.service-unknown`, nothing registered, booted out or restarted; `service-unknown.json` written |
| `launchctl bootout` | throws, nothing further |
| `bootstrap`, `kickstart`, `systemctl enable/restart`, `schtasks /Create`, `/Run` | notice `service-failed` with the reason |
| `loginctl` | the detached loop is used |
| `daemon-reload`, `schtasks /End` | ignored; the following call reports |
| register replica (`enable`, `bootstrap`) | `false` after the retries; on `unknown` it is not called at all |
| restart replica (`kickstart`) | confirmed by the pid, else throws in both languages |
| `psRows`, `orphanCandidates` | `null`: nobody is an orphan, nothing is ended, no lease counts as abandoned, the stopped-seen record is kept |
| `sysctl` pressure level | not counted |
| `taskkill` | the outcome is checked by `alive()` |
| adopt (install) | restart `skipped` |
| emergency mounts, open files, table; `umount` | `null` (kept); `false` |

Status and doctor show `unknown` with the reason in English and German.

## Result (copy of the checkout, sandbox without network, launchctl, sshd, umount, hdiutil, diskutil, signals to others)

All 27 mesh test files, against the same copy with `holder-shared-mesh-2` only. The remaining reds are red there too and need the machine:

| File | Red | Base |
| --- | --- | --- |
| `🧪️tests/🟦️.ts` | 4 (collect of real images) | 8 |
| `🧪️tests/🪪️identity` | 1 (copy path one character too long) | 1 |
| `🔭️census` | 1 (`diskutil`) | 1 |
| `🧹️build-outputs` | 1 (`hdiutil`) | 1 |

`🔌️commands` 23 pass, emergency 21, reclaim 20, doctor TypeScript 12. No new type errors in the mesh.

**Not compiled:** the four Rust files of the doctor (probe, analysis and their test). Not run: Linux, Windows.
