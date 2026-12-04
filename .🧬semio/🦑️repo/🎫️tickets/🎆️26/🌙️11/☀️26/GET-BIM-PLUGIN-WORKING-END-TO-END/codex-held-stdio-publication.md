# Held-source stdio descriptor publication

Read-only source trace; no command or publication run. Once the managed `bim-native-pages` capture exists and its proof is current, invoke the canonical command from the live Original workspace:

```sh
repo ./📜️script.ts components describe stdio-bim --profile prototype --facet model --snapshot-root /Users/ueli/.l/3f08/s/bim-native-pages
```

The describe argument parser accepts `--snapshot-root` as an absolute managed checkout. `describeComponentsV1` checks that the Original workspace and requested profile match, creates the stdio-BIM plan from the live repository, and calls the driver with `describeMode: write` and the selected `snapshotSources`. The driver verifies the path is a managed snapshot for that live root, holds its lane and requires the snapshot proof; Cargo, configuration, lock and provenance then read the held source. Without a `preparedCut`, `componentDriverStagesV1` sets `targetRoot=repoRoot` and uses the origin manifest. Since the Original is live, the canonical describe stage settles the pair at the live stdio-BIM component owner, even though its guest was compiled from the held cut. The stage validates the guest's described identity and strict canonical JSON/pack semantic parity before write.

This differs from launching the entire repo command with the held tree as its Original root. In that case the target is the held root. `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` alone does not redirect the descriptor writer to live, and the managed snapshot's own-write adoption policy lists only Cargo.lock and bun.lock, not the descriptor pair. Do not copy held output over the shared live files or assume automatic adoption. The two descriptor files publish as sequential atomic renames, not one transactional rename; retain their pre-run hashes, coordinate live peer writers, wait for complete successful command, then independently verify the final pair, roster and source/component receipt. A successful build of an old cut must not be called current if its selected inputs have changed in live. Preserve any concurrent peer changes rather than overwrite them blindly.

The exact publication target is the live `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component` directory. The explicit held snapshot is a supported option, but the live planning and preparation stages remain real dependencies; an input/lock drift or descriptor emitter/provenance check may still reject the run. The separate registration and IFC integration tests and native runtime checks remain outstanding.
