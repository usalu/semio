# Independent R370 regression preparation

`ifc-r370-browser-sweep.ts` retains 405 of the 406 original R369 test paths, replaces the frozen unsupported-texture diagnostic with `ifc-r369-diagnostics-browser.test.ts`, and adds signed-texture browser and unit tests: 408 files across 18 slices. The provisional, pre-install case fingerprint is `1876167c82844c3c3a6996ef9c45e031f25a17fd594fcef23d73dd2b8389ad1f`. The unchanged R369 baseline fingerprint and local corrected/signed dependency closure are included. Roster and fingerprint verification passed `20261231T192324388Z-14728-6613py`. Both normal and authenticated ten-asset R370 layouts verified against package SHA-256 `8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a` in `20261231T192311955Z-12187-yuqj3h`.

`ifc-r370-test-binding.ts` uses a Bun preload with exact source SHA-256 checks to rebind only the two frozen R369-hardwired test paths and package pins to the normal R370 package. The original files stay unchanged. A deliberately nonmatching test filter loaded all three bound test cases in `20261231T192247515Z-7033-c4hq8o`, then returned exit 1 because zero tests matched; this exercised module loading, not browser behavior. The first preload CLI ordering attempt was incorrect and did not execute a test; the runner uses the corrected `bun test --preload` order. Slices 15 and 16 use the authenticated R370 directory for owned and signed texture browser tests; the rest use the normal directory.

Provisional managed invocation (do not launch until recomputing after R369 source installation):

```sh
repo tools exec bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/ifc-r370-browser-sweep.ts' './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/r370-a' './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/r370-auth' 8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a 1876167c82844c3c3a6996ef9c45e031f25a17fd594fcef23d73dd2b8389ad1f --language=en
```

No R370 full scan was launched, and no frozen R369 tests, registry, release composition, or ordinary source were edited.

The signed unit test now imports `candidateUpdates` from the R370 portable recipe. Its static and dynamic source-cut imports are traversed by the suite fingerprint, and the runtime-read `ifc-r370-predecessor.json` is explicitly included. The updated signed test passed two cases / 109 assertions in `20261231T192437690Z-29345-y4pxi8`. Since the R369 fingerprint also binds ordinary source dependencies, its baseline assertion and the successor fingerprint must be re-evaluated after physical R369 source installation; the printed invocation is not yet a release-ready receipt.

The installed-source-aware signed unit test passed a further 109 assertions in `20261231T192400816Z-22431-7q8o5z`. A separate audit of the ordinary R369 install found no overlap between its eight changed source files and the 31 transitively fingerprinted dependencies of the two frozen R369 browser additions (`20261231T192506450Z-34630-kea4nh`). R370 still computes its full live fingerprint after the predecessor lands.

The coordinator `20261231T192708797Z-57770-70bjmd` waits for successful physical R369 publication. It verifies the staged predecessor and exact signed candidate, regenerates and checks the one-file ordinary source plan, runs the full 408-file suite through managed capacity, and hands off only complete exact evidence to the R370 gate.

After physical R369 publication, the independent R370 fingerprint remained `1876167c82844c3c3a6996ef9c45e031f25a17fd594fcef23d73dd2b8389ad1f` (408 files, 18 slices, `20261231T192908583Z-79893-rqyy7f`). The live-source one-file plan SHA-256 is `0988a5d4745943adf4778ac733bfc14800bfffabee8f46c8e304c8d2f2a2171e` and passed no-write installation preflight. The regression coordinator is waiting for allocator admission.

Nested repo invocations share their parent’s run record through the inherited run directory. The active R370 coordinator was designed to discover a child run ID, which this invocation mode does not issue. Its active suite was preserved. A guarded recovery `20261231T193025158Z-94497-nnh9pp` awaits the original parent receipt and admits its explicit missing-ID termination only with the pinned launcher source, the exact completed suite footer and all fully accounted successful slices.

## Exact R370 suite completed

All 18 partitions completed with zero failing tests in managed owner `20261231T192708797Z-57770-70bjmd`. The outer owner checked child exit zero, then exited 1 solely at `AssertionError: No managed R370 qualification receipt` because the nested command had no separate run header. The corrected recovery checks that exact terminal assertion and prior owner hash, the full ordered file membership and results, both candidate artifact layouts, registry `1876167c82844c3c3a6996ef9c45e031f25a17fd594fcef23d73dd2b8389ad1f` and the current live source preimage. Its no-write `--verify-nested` mode passed in `20261231T200309914Z-3496-ixlrjw`, authenticating all 408 files, 717 cases, and 28,001 assertions. The prior R369 staged package and the one-file tight update plan were authenticated again. The corrected, managed physical publisher is `20261231T200316715Z-10330-sfywfy`. Source installation, exact ordinary-build reproduction, physical staging and post-stage Chromium remain pending in that run.

## Physical R370 release

`20261231T200316715Z-10330-sfywfy` finished exit zero. The completed publisher installed the one allowed IFC texture source file, reproduced the ordinary ten-asset build, staged it in `/Users/ueli/Documents/ifc.semio-tech.com` and passed live Chromium signed repeat in direct type and placed model previews with exact native exports. The independent physical manifest read in `20261231T201440786Z-2828-tlkp4g` authenticated all ten assets at `8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a`. Commit and push remain with the user.
