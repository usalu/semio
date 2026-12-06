# Retained Hub Cut Prerequisite Audit

The active private signed Hub captured source cut 8f44963870e5 before its native compilation. A bounded physical check found no bun.lock at that snapshot root (lstat ENOENT), although package.json and the retained Preview2 patch/WASI sources exist. The authored snapshot protocol closureRootEntries includes package.json and bunfig.toml but omits bun.lock.

After the Host, withRetainedHubPluginModuleAssetsV1 invokes withRetainedHubPreview2ShimV1, whose schema requires the retained bun.lock and whose retained source reader directly lstat-checks it and compares its hash to snapshot rows. It must fail before producing the Preview2 payload. The retained actor compiler likewise reads browserActorRepoRoot/bun.lock, so it has the same missing prerequisite. The active immutable cut cannot be repaired by copying live data into it; a policy correction and a new authenticated cut are needed.

The cut does contain the selected font manifest, Hub lock, framework lock, S lock and native-transpiler lock. Their presence does not establish that their preparation, compilation or locked fetch will succeed. No build, process, cache or source was modified in this audit.


The schema closure now includes bun.lock. A bounded real default snapshot fixture failed before the change with ENOENT and passed afterward; it verifies the lock bytes, snapshot-row SHA-256, independent Python snapshot digest and a distinct new cut after a live lock edit. The existing closure test also passed (2 tests, 7 assertions). The live root lock is a physical regular file, 605,446 bytes; neither root nor global exclusion lists contain its name. The issue was the positive closure allowlist. A new snapshot is required; the running retained snapshot remains immutable and unchanged.

## Source prerequisite repair

The first private signed cut `8f44963870e5` omitted the physical root Bun lock. The default capture allowlist included the root package manifest but excluded the lock that the retained Preview2 and signed actor stages read. I stopped only that owned launch after proving the cut could not satisfy the later source requirement. The default snapshot now includes `bun.lock`, with a real bounded capture and independent digest fixture. The retained Hub runs the same physical asset and locked-package source checks before native compilation. Five Preview2 tests passed with 67 assertions. The new private launch was submitted under PID 84938 and still needs an actual signed browser result.

The owned replacement cut is `355331472ef7`. Its physical `bun.lock` is 605,446 bytes with SHA-256 `c1232bc52267b3a1ea98f5fd38353d0023fd4672f9ad5ad51fd03975b31bab3f`. The real two-package descriptor preflight accepted GIS and Stdio, and the Preview2 source gate settled before the native build began. The first native checkpoint showed 137 actual artifact events. This verifies the immediate source omission is fixed in the run, with the final native compiler memory result, signed catalog, and browser still pending.
