# 🐣️ "retained-births 21 GB, image-held": the same images counted twice (2026-12-24)

## Finding

There are no dead image births on the workers that were looked at. The census category `retained-births` walked the whole of `<checkout>/.cache/b`, including every partition image, which `build-images` counts again.

| worker | `retained-births` | image files under `.cache/b` | sum |
|---|---|---|---|
| g1-m14 | 20.9 GB | d 19.5, p 1.48, t 0.20, l 0.03, o 0.01 | 21.2 GB |
| g1-m18 | 21.1 GB | d 17.38, p 2.70, g 0.85, l, o | 20.95 GB |
| g1-m13 | 2.9 GB | p 2.35 | 2.35 GB (+ unit store) |

- The collector of that name removes only `birth-*`, `torn-*`, `*-stranded-*` folders. The collect logs show its step with 0 bytes and no kept or removed row.
- "image-held" is the label the gate gives every tier 5 row that is left; it is not a finding about holders.
- The dependencies images are live: `.cache/b/d/m` is mounted on m14 and m18. Who has files open in them cannot be read over the mesh. Their age is not in the status.

So no new collector for births: there is nothing for it to remove. The live image is the real 17 to 20 GB per worker, and shrinking it needs either a look inside (not possible from here) or a smaller image format.

## Stage `~/.local/share/semio/disk-stage/births-census`

1. The census counts as `retained-births` only the folders that collector may remove.
2. New: `held-stale.evidence.jsonl` is removed 7 days after `held-stale.evidence.done` (`{"version":1,"sha256":…,"date":…}`) has named exactly its content; without the marker it stays. The working file `held-stale.jsonl` is never touched. It runs with every unrestricted disk collection of the mesh, not on a timer of its own.

Tests: new files `🧮️births-census.test.ts` (with `du` as the oracle) and `🧾️held-evidence.test.ts` (with `shasum`), both failed first; mesh tests 59/0; quick check. No Rust twin of either.

## Collector run of the same morning (`repository-partitions`, real)

| worker | dry run | freed | why less |
|---|---|---|---|
| g1-m14 | 3.8 GB | 2.3 GB (`rust`) | `products` held by then |
| g1-m18 | 2.6 GB | 0 | `products`, `rust` held |
| g1-m17 | 3.1 GB | 0 | `rust` (18.3 GB) and `products` held |

## Seen on the way

- g1-m17 has mounted lanes of a second checkout path (`~/.l/5312`), g1-m18 of `~/.l/f252` (9.8 GB image). Nobody collects these while they are mounted.
- g1-m17 fell to 8.1 GiB free.
