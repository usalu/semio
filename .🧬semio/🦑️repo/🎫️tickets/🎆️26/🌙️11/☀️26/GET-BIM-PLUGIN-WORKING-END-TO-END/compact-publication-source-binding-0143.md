# Compact publication and source binding, 01:43 UTC

The compact site serves content-addressed logical objects at the release-tree URLs declared by its pinned manifest. Its native ownership receipt is `.semio-site.json`. The normal split static host publishes a separate `/semio-site.json` transport manifest. The compact fixture reproduced a real HTTP 404 in the standard release publication verifier when it required the split manifest on both formats, `20261230T013732047Z-16935-p5hgji`.

The acceptance runner sets the compact format only after selecting the host that checks the explicit candidate receipt pin. The verifier checks the same immutable route again and probes both raw and precompressed representations for compact objects. It refuses missing or ambiguous representations and checks the exact uncompressed length and SHA-256 from the independent local transpile receipt. The packed host keeps its original required split manifest and checks its compressed parts. Neither layout substitutes the native ownership manifest for the split-manifest schema.

The independent publication process now uses the runner's issued Cargo workspace mirror resolver for requested paths absent from the source receipt. The sealed compact fixture exercised the actual `verify-bim-publication.ts` process against a local compact HTTP host, both core representations, an independent canonical source receipt and a synthetic Cargo witness under a real closed workspace alias. It required current source verdict, exact component receipt and compiler input bytes. Final integration passed `20261230T014114790Z-42695-rb5yeb`. The runner and static fixtures passed 41 tests `20261230T013820046Z-22566-it8a4t`. [The browser route audit](release-browser-routes-0139.md) records exact routed manifest, bridge, descriptor, shard and dynamically declared core response coverage, including neutral negative vectors. These are fixture results, not a released BIM build or browser result.

Both the isolated and combined semantic gbXML/SVG oracles had drifted back to the live working directory even when the runner held a release cut. The existing pinned-root fixture failed both isolation and relative-root rejection `20261230T013954066Z-33117-bddq3e`; the restored shared source-root helper passed both fixture cases `20261230T014012053Z-35154-a6nhdv`. The recommended full acceptance invocation runs all House formats in separately closed browser phases, retains the separate Viewer scenario and runs the same paired IFC/BCF evidence check. The prior combined sweep exceeded the process limit during gbXML.

## Source digests

- bim-static-core.mjs `01900ab54335fb4245458e569e93eafe8da089cd22f46a93bfcdfdd7cf63ca14`
- bim-static-core.test.mjs `d3cc15c343ec6b0f2982341c440ac8481e113ba3014499d50947a2a5a2a7f424`
- bim-acceptance-runner.mjs `38100ab87472dce447ef683eacc9e54c74e2e5bfa73bdef7666cd00f0db925a4`
- bim-acceptance-runner.test.mjs `3098f7678aabe13f6a90c7434ee20e02b62c9996f5b550a34a1462e8a3c8d794`
- verify-bim-publication.ts `89a7926510b80027b561cda592987bba66872f704cfa3d965b9abe48136efa18`
- bim-house-single-format-oracle.py `857d5168a4765f10bedb9b7130f4fb9cab06b87213bcb776d36c10181a3bd4f8`
- bim-world-format-oracle.py `29bc4a205aa7092d536f4ec27612c3e075f9d5d0ce689fdb95cbc35845dbdf33`
- bim_oracle_paths.py `868d9d32df23181ee3cdaa17b1e4bc711a1b6d48cfd3a3ce12f4ff48d10d56d3`
