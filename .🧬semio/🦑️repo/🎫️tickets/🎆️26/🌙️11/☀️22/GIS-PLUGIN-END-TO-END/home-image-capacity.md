# Home compiler image capacity (2026-12-22)

## What the failing mount really is
- The refused mount `~/.l/3f08/x/p-16c1dec9/m` is the funded case-sensitive compiler child (`darwin-compiler-apfsx`, UDRW, 12 348 030 976 B = 11776 MiB), not `.cache/b/p/fixed.dmg` (that one is a different 24 GiB image, 5 % used, 19 GiB free).
- The child is funded by the parent `~/.l/3f08/x/p` (16 GiB, policy `darwinCompilerParent.capacityBytes`, usable 15.93 GiB, `maximumArtifactBytes` 32 MiB). The parent holds nothing but the child charge (11.56 GiB), so about 4.3 GiB of its funding is unused.
- Size comes from `darwinCompilerLaneGeometryV1`: workspace 4 GiB + lane birth floor 4 GiB + container overhead 3.5 GiB = 11.5 GiB, rounded to 12 GiB. Nothing in that quote knows a component build, which needs about 3 GiB still to write plus the 2 GiB storage reserve of the gate.
- Content now: `u` 4.1G (lane `pacf561` 3.8G holds the GIS wasm target and is held until 02:16), `cargo` 2.0G, `published` 0.9G, `pinned` 0.4G, `b` 0.5G; 7.5G used, 4.0G free. The gate needs 5101 MiB, so it is 1.1 GiB short and no rung can honestly give that (nothing is stale, `repo cache gc` frees 0 B).

## Why the rungs could not help
- `reconcile`, `retire` and `reclaim` all ran: `components/runs` holds no work any more. `wcpvmuP` (owner `endedMs` 00:58:50) and `wmMMbci` were trimmed by `endRunV1` the moment they ended (14 MB of report left each, verified); the 541 MiB seen earlier were already gone when the refused command (pid 95964) asked, which is why the gate said "no stale component run was left to retire". The retire rung works as designed.
- `grow` cannot act: lane images (`ensureLaneImageV1`) exist only for roots below `.cache/b/r`; the funded child is an image of its own whose size is pinned by its host commitments, its mount, its receipt and the parent's journal charge, and APFS resizes only detached images. Growing it in place is not a thing; rotation (`nativeImageRotationV1`) covers shard images above the platform cap, not funded children.

## Change
- `substrate/🧬️schema/🔣️.json`: `Protocol.componentBuildBytes` = 6 GiB, the room of the largest component build (3 GiB growth of GIS, the 2 GiB gate reserve, 1 GiB slack).
- `layout/🟦️.ts`:
  - `darwinCompilerLaneGeometryV1` takes an optional `componentBuildBytes` and a `funds` predicate and quotes the largest unit-aligned lane between the base lane and base + component room that the parent funds (binary search; never below the base lane, so a small parent yields the old quote, not a new refusal).
  - `pinnedDarwinCompilerChildGeometryV1`: a committed child (its receipt exists) keeps the geometry in its own `image.json`; nothing that is already born can drift from its pinned commitments.
  - `darwinCompilerChildUndersizedV1`: pure verdict that a pinned child is smaller than the quote.
- `layout/⚓️active.ts`: `repositoryFundedDarwinCompilerPlacementV1` uses the pinned geometry when the child is committed, else the sized quote with the parent as the bound. Result: a freshly funded child on this policy is born at about 15 GiB (parent bound) instead of 12 GiB, an existing child is untouched.

## Tests (bun, SEMIO_LANGUAGE=en)
- `layout/🧪️tests/lane.test.ts` + `lane.json`: sized quote against a SQLite oracle (`max(base, min(want, fundable))`) incl. parent funding all / part / exactly the base / less than the base, and declared capacity below the lane; base-only quote unchanged.
- `layout/🧪️tests/pinned.test.ts` + `pinned.json`: committed child keeps its size (12 and 15.2 GiB), uncommitted child, torn record, record without headroom unit, record below payload; undersized verdict rows.
- Whole `🏗️compiler` directory: 139 pass; the 7 failures are outside this change (missing export `describeHostCommitmentHoldersV1`, `ports.lease`, `Setup owner required`, receiver admission) and fail without the geometry code path.

## Not done, and why
- No automatic refund of the existing 12 GiB child. It would have to retire the child (its whole store: lanes, unit cache, `published`) and birth it again under the host commitment, exclusive and while nothing holds it. That destructive path cannot be exercised here (no real hdiutil/commitment run, cargo and fleet are shared with other agents), so it is left to an explicit idle-time step rather than a silent one in the build path. `darwinCompilerChildUndersizedV1` is the verdict that step should use.
- A simple retry of the GIS2D playground on this Mac does NOT pass: the child stays 11776 MiB with 4.0G free and the gate needs 5101 MiB. It passes after the compiler child is retired once while idle (it is rebuilt at about 15 GiB, 7 GiB free after the same content) or when enough of `u/l/pacf561` (held until 02:16) / the cargo caches can go.
