ready to land: /Users/ueli/semio-wave-sp/1203/IM1/stage

# IM1 (wave 1203/12): nested graph fixtures live outside every managed native parent

Queued as `IM1 ... LR1` (depends on LR1: the fixture budgets and the stale-test moves are LR1's).

## Decision

Option B: a nested test checkout never mounts below another managed image; it mounts under its own funded budget outside the parent. Option A (the parent funds its nested images by construction) was rejected.

Why A does not work: a parent funds only the children it allocated itself, as journalled allocation rows (`openRepositoryCachePartitionV1` is the owner of the private graph, nx and lease images, not the products image). Sizing the 4 GiB products image from the sum of the nested budgets would not create those rows, so every nested image would still be a foreign mount, now merely roomy. Making the products image fund them means making the products image the owner of three partitions that production never nests (in production graph, nx and leases are sibling top-level partitions of the checkout), which bends the model to fit a test layout.

Why B is the right design: the refusal itself prescribes it ("a test sandbox must live outside every managed native parent"). Memory and disk stay bounded by construction because the images are sized by the budget policy of their own workspace; custody stays fail-closed because the receiver is untouched.

Measured root cause (baseline, overlay with LR1 stage): the fixture default placement `products` created `<private>/.cache/b/p/m/gf-*/.cache/b/{g,n,l}` inside the products mount; the receiver of the products image then found `.../gf-*/.cache/b/g/m` mounted, not funded, no live lease holder at that moment: `NativeStorageForeignMountError`. Placement `workspace` (already used by the three publication tests) mounts under `<private>/.cache/graph-fixtures/gf-*`, outside every partition mount: that test no longer sees a foreign mount.

## Change (schema-first)

- New schema `nx/📦️graph/🧪️tests/📥️store/🧬️schema/🔣️.json` (`Placement`, bilingual en/de refusal).
- `📥️store/🟦️.ts`: single placement. `nxGraphFixtureParentV1`, `requireNxGraphFixtureWorkspaceV1` (exact name, one level below the fixture parent, below no partition mount). The `products` placement, the `placement` parameter and the products-hosted `recoverNxGraphFixtureV1` (no callers) are removed.
- `📥️purpose/🟦️.ts`: the purpose parent no longer opens a products reader; the proof is checked with `requireNxGraphFixtureWorkspaceV1`.
- `publication/🧪️tests/🟦️.ts`: the three `"workspace"` arguments dropped (the only placement now).

## Tests (independent oracle: Python replay)

- New `📥️store/🧪️tests/🟦️.ts`: placement accepted/refused for 13 paths (parent, nested, products mount, tmp below it, sandbox root, overlong), bilingual refusal; agrees with a Python path replay. 1 pass.
- `cleanup/🎛️command/🧪️tests/🟦️.ts` gains the fail-closed test: an unfunded image of a nested checkout below the products mount with no live holder is still refused as foreign (en+de, device/mount/image named, not retried); with a live holder it stays tolerated; the same image outside the parent is never inspected. Python replay agrees. File: 9 pass.
- `Nx native graph backing funds an isolated pool and drains actual nested images`: red before (foreign mount), green after (overlay, filtered run).

## Not green: two of the three, for different reasons (diagnosed, not shipped)

With the foreign mount gone, the other two isolated purpose tests fail one layer down, independent of placement:
1. Pressure (`...ALL parent and selected child...`): refused demand 400 MiB no longer exceeds the pool (nx image is 1.5 GiB outside the nested layout, the old 1.2 GiB came from the 4 GiB parent); stale fixture numbers. A child of 450 MiB plus refusal 450 MiB trips `maximumPoolBytes` by cond. 1 of `nxGraphCacheCapacityV1`, but after the refusal the child cleanup hung until the 100 s test timeout.
2. Watcher (`...watcher metadata...`): the first refused op closes the Original (first-failure cascade), so the test's later spawn/second refusal/receipt flow cannot run; restructured prototype (refusal captured and rethrown last, malformed refusal as its own purpose kind) produced proof and refusal, but the receipt comparison fails `wireSha256` and a 2 ms deadline drift (`strict same-wire`), i.e. the receipt contract is stale against envelope renewal.
These edits were reverted from the stage because end to end they were unproven. Follow-up lane: purpose-child receipt contract (wire/deadline), one-refusal-per-Original restructure, pressure numbers from schema.

## Other findings

- `publication/🧪️tests/🟦️.ts`: 8 fail with and without this stage (first failure in `📦️transaction`, LR1-touched file), not caused here.
- Typecheck of the stage files: only 2 errors, in the overlay-filtered graph test file (my skip hack), none in the stage.
- Leftovers: boot overlay and all mounted images of this lane detached by device and deleted.
