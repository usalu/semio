# BIM native raw export and Pages packaging

The seven-path raw exporter is staged against the held BIM source at `🗑️generated/export`, with native receipt `725b86116cd4d356cf83ade3930fafcd55ff412924fec694d23027c7d5743044`. Its stage SHA-256 is `ee6d8f699e2fedd40f1f2bf8024b2d0a0d354acd3fa9428b27c1fff3c6a9460f`. The current [exact review](bim-raw-export-review-0451.json) hashes to `bef5584846c56eca5347b18860bf736ef680a2a3a18f45353ba46629e790aa35`. The initial review was refused when a source file changed before staging. The current review was independently checked against all seven held preimages and live postimages by run `20261230T045132149Z-19640-e3dkc3`.

The private workspace keeps its machine state at `<workspace>/.cache`, which is outside the protected source ledger and inside the native browser packer's workspace boundary. The private-workspace fixture verified this placement, the exact source digest and the retained build workspace. The packer acquires the native BIM Vite reader with ownership `os-dev:bim:react`, copies only declared regular files, checks reader custody on release, and issues a sibling export manifest. The compact wrapper accepts the pinned candidate-source and quarantined-build receipts and separately verifies the native export manifest and every raw byte before and after the finisher. It accepts distinct, non-overlapping physical paths under the private workspace. The finisher loads its path policy from the held candidate, independent of the launch directory.

[Issued Vite reader proof](bim-raw-issued-reader-review.md) passed both cases, with ten assertions and an independent Python digest oracle. The private fixture had a genuine native product publication. Deliberate mutation before reader release caused rejection and removal of the raw export. The packaging and acceptance rehearsal suite passed 19 tests with 92 assertions in `20261230T045606702Z-33769-vkev80`, including a realistic Vite layout, the independent SQLite binding vectors, the finisher from another launch directory, and a disposable Pages install with tampering cases. The finisher regression fixture failed at the working-directory-dependent rules lookup in `20261230T045514021Z-31099-jyrct7`. The first combined post-fix run exceeded one existing fixture's default 5-second timeout; the full run succeeded with a 20-second test timeout.

## Exact packaging inputs

Run `20261230T045601974Z-33466-y9wl9e` verified the local Pages HEAD `d1c7136d41ec3210b28b52beaf481dac68b9be8f`, the previously reviewed baseline digest, and both release descriptor inventories. It copied the two exact descriptor inputs to the ticket outputs. Use these paths and SHA-256 values with the packaging wrapper:

| Argument | Ticket-generated file | SHA-256 |
| --- | --- | --- |
| `--previous` committed | `pages-committed-descriptor.json` | `0d7e647a77972d54d976d285cfad7628b1654596ff1c2e7c67d27a96bcb2ef79` |
| `--previous` current | `pages-current-descriptor.json` | `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a` |
| `--baseline` | `pages-resume-baseline-1229.json` | `f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a` |

The `--checkout` is `/Users/ueli/Documents/bim.semio-tech.com`. This step only read the Pages checkout. The baseline was used for two exact historical upgrade cohorts.

## Release status

Native terminal 35779 is the sole producer of the frozen `am → ame` lock output. Its Writer bridge is the second of 254 affected workspaces. The scheduler has ranked the Writer bridge's 512 MB tool request first and it remains queued for host memory. [Capacity and fleet audit](frozen-lock-capacity-continuation-0415.md) found no supported live move or reuse of partial resolver results. No completed `ame` group or quarantined BIM build exists. The issued-reader fixture exercised a small native publication, and the finisher exercised a Vite fixture. The real candidate has yet to confirm product output custody, full browser behavior, preview quality, speed, historical upgrades and installation. The local Pages checkout still has its existing release.

After the native lock finishes, use [the continuation](RESUME-1229.md) for the frozen lock review, combined source capture, governed build and compact packaging. [The acceptance path](nearest-browser-acceptance-0450.md) identifies the real browser and local install proof required for that compact candidate.

## Native launcher check

[Native dev dispatch preflight](bim-raw-dispatch-review.md) passed the exact BIM raw export arguments against a private issued Vite publication through the real `DevScript` dispatcher. A separate process-level check showed that putting `repo` between `📜️script.ts` and `dev` routes to the build-only registry and rejects `dev`. The package wrapper now invokes `📜️script.ts dev browser-pack ... --raw` and requests release mode explicitly. The protected build target continues to use the build entry with `repo run`. The corrected process-level check waited for native memory admission and was cancelled before it ran.

The frozen lock readback watcher started in terminal 16674 at 05:00 UTC. It polls the exact native run receipt for owner 36186 and runs the existing frozen verifier only after the native resolver finishes successfully. It does not start a new resolver or select between unexpected lock paths. The audited candidate still has no completed lock.
