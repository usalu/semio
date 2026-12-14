# PDF Launcher Source Admission Repair

13 December 2026, 22:05 UTC

The first install after native-cache recovery reached Cargo planning and then failed source admission for `semio-framework-capacity-decision`. Run `20261213T215334873Z-83944-dun0pn` reported 266,347 bytes of authored Rust against a 262,144-byte limit. That figure is exactly 100,261 bytes in the first nine Rust sources plus the 166,086-byte JSON asset read through `include_str!`. The physical reader ignored the walker's embedded classification, and the final admission totals also counted embedded inputs as source.

I corrected the physical budgets and final, deferred and reused authored counts. The existing embedded-file limits and content hashes remain enforced. The new neutral fixture failed before the change on a 300-byte embedded input with 55 bytes left in the authored budget. After the fix, all four new cases passed using SQLite as an independent oracle. The check covers authored overages, embedded data larger than the authored allowance, a shared path that remains one provenance identity, and an overage when that path is used as Rust source. The existing storage recheck oracle now expects one read of identical closures and still checks each unit boundary. Managed run `20261213T220349677Z-8225-3s796m` passed 26 tests in five files on snapshot `a9835b1551b5`. The current source and its regression fixtures are preserved in a recovered local ZIP, SHA-256 `f9ce8452d83b33c40955d24542052f395b1bbf595c85f0aba943cc088f5d685c`. Replica acknowledgement is unverified.

The official receipt verifier now requires the staged declaration and all three editor shard manifests for the carve. All four Python fixtures passed in `20261213T215719524Z-94198-is54t8`. The retained historical editor receipt still fails comparison, with 11 missing inputs and 19 differing inputs out of 30 expected.

Fresh local launcher install `20261213T220302730Z-6513-2pici1` is active. Its build scheduler helper was produced and its native lane image was created. Probe `20261213T220349667Z-8224-1l1fgj` is gated on actual activation. If that succeeds, `20261213T220423241Z-9336-53mpol` resolves the exact editor and declaration Cargo graphs in the private stage, proves the aggregate absent from the Wasm editor graph, and stages the two focused workspace locks against recorded preimages. The guarded write test confirmed that it retains live bytes and refuses changed preimages. Focused locks serve the isolated editor proof. Full workspace lock validation, browser verification and standard publication remain pending.

The live install has now passed the earlier source-admission failure and acquired a one-core compiler lease. At 22:05:26 UTC it was requesting a 2,048 MB Cargo memory grant, with 1,787 MB spare at that sample. This is measured in `20261213T220526959Z-11939-hj1js9`. The workspace probe remains queued behind actual launcher activation.

## 22:07 UTC checkpoint

The launcher admitted the Cargo build and had emitted 132 distinct non-fresh compiler artifact names by the 22:07:22 UTC observation in `20261213T220722891Z-17701-flbyqf`. It has yet to finish or activate. The same observation matched all 25 staged existing preimages and found no conflicts on staged new files.

Managed continuation `20261213T220449181Z-10314-no9pz3` runs the staged Wasm type check after the focused locks resolve. Continuation `20261213T220702242Z-16711-5bafiq` waits for that exact result, then runs the staged native Source laws, the locked managed Wasm capture and the four fresh browser journeys sequentially. The browser run uses the retained diagnostic transport and a separate data directory. Standard launcher and publication acceptance remain a distinct pending gate.
