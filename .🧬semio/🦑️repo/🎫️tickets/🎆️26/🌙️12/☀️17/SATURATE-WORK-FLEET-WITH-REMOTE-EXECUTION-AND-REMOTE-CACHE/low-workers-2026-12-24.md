# 💽️ Low workers: what declared collectors would free, and why the images are large (2026-12-24, about 06:45 to 07:20)

Read only: `repo fleet collect --dry-run`, `fleet status --section=hosts`, mesh `status` and `log`. Nothing was freed.

## Free space (GiB)

m17 11.1, m01 14.8, m08 17.4, m13 19.7, m07 19.9, m20 20.8, m02 21.9, m14 23.3, m10 23.6, m18 23.7, m12 25.4 (offline), m03 26.5.

## Dry run

| worker | would free | from | kept |
|---|---|---|---|
| g1-m14 | 3.8 GB | `repository-partitions` (rust 2.3, products 1.5) | unit-cache: "hash area not supported by the installed repo program"; content store held or idle (0.2 GB); leaked processes owned (4.9 GB of memory, not disk) |
| g1-m18 | 2.6 GB | `repository-partitions` (products) | as m14; the `content-store` class **failed** (no reason in the answer) |
| g1-m13 | **not determined** | the request expired unanswered twice (all classes, then five) | |

`cache-images`, `build-outputs`, `ticket-output`, `worktree-cache`, `implementation` report 0 on m14 and m18. `repository-partitions` removes only below the hard disk floor.

## Why the space is where it is (disk census in mesh `status`, GB)

| | m14 | m18 | m13 |
|---|---|---|---|
| dependencies image `.cache/b/d` | 19.5 | 17.4 | none |
| `retained-births` (census name for the rest of `.cache/b`) | 20.9 | 21.1 | 2.9 |
| other placed images | 1.4 | 19.3 (`.l/f252/x/p-…` 9.8, `.l/3f08/x/p-16c1dec9` 8.6) | 7.4 (`.l/3f08/x/p-16c1dec9`) |
| worktree source | 20.8 | 20.5 | 20.4 |
| replica state | 8.2 | 0.9 | 0.9 |
| build outputs | | | 15.5 |
| `~/.cache` (user cache) | 0.4 | 15.8 | 0.1 |

- **Dependencies images** are large because they now hold the installed dependencies: on 23 Dec these two were born but empty. Their content cannot be listed from here (`.cache` is protected over the mesh), so whether all of it is needed is not checked. Budget for that image is 27 GiB (`dependencies-image-size-2026-12-23.md`).
- **The label "image-held" in the gate's refusal is not a reason.** The mesh code writes it for every tier 5 row that is left (`🕸️mesh/🟨️.mjs` around line 1637). It does not say that anything holds the image.
- **`retained-births` 21 GB is not births.** The collector of that name removes only `birth-*`, `torn-*` and `*-stranded-*` folders; the logs show its step with 0 bytes and no kept or removed row. The census counts the whole of `.cache/b` outside the images under that name, which includes the Rust unit store. So the gate's message points at a collector that cannot touch those bytes.
- **m18 has things no collector declares:** `.l/f252` (the lanes of another checkout path, 9.8 GB image) and `/private/tmp/p7.sparseimage` (4.4 GB, a name given by hand). Not touched.
- **m14 gate:** a `collect` from g1-m18 at about 07:05 ran 367 s, freed nothing and timed out at 23.2 of 24.0 GiB floor.

## What would move the figures

1. Land `unit-cache` handling on the workers: today both answer "not supported by the installed repo program".
2. Rename or split the census row and the gate reason, so that a refusal names a collector that can act.
3. `.l/<other checkout>` needs an owner: the orphan pruning of the lane store removes such a folder only when its lanes name a root that no longer exists.
4. g1-m13 answers no collect request; its census lists 15.5 GB of build outputs.
