# ShellHost plugin group plan recovery

The live shell lifecycle module imports `./group-plan.ts`, but the leaf and its associated test materials were absent. Peer `g1-m11` had a compatible authored version; other reachable peers checked did not have the file. The existing lifecycle call uses the peer leaf’s signature and semantics.

Restored all three missing files using exclusive-create writes:

- `group-plan.ts` — SHA-256 `f714089dff7d3220fb99f812812c1a3fc51af8f2154a0b49cfb357b6ff33e8cf`
- `group-plan.test.ts` — SHA-256 `b5e354f9783fa26a1a94914385651648faa734c8f3416fef7cb8dbdc2601b73d`
- `group-plan.cases.json` — SHA-256 `28dc81aa1afd339b163239d1051b34c68b1b892d81b61fb8f2ad3ca74fc9f2b9`

The leaf plans dependency-first activation, dependency-safe retirement, retains active dependencies outside the selected group, protects required plugins, and reports blocked IDs. The authored cases cover those behaviors, cycles/missing dependencies, and on-demand edges.

Validation used the repository-registered Vitest runner:

```
repo tools exec --light bun -- x vitest run './🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-plan.test.ts'
1 file passed; 7 tests passed
```

The higher-level repository test-file RPC remained queued, so it was stopped after this direct focused test passed. No build was started.
