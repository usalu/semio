# 🧭️ A test asks a worker only for what it can read (30 December, 18:55, proposal)

## Today (read in the code)

- The request carries the hub's cut: per origin the last journal position the hub has applied (`🔬️checkout-test/🔌️client/🟦️.ts` 82).
- The worker waits up to 8 s until its replica covers the whole cut, else "replica-behind" (`🧭️replica/🟦️.ts`, `awaitCheckoutRevisionV1`). So any new file anywhere counts, also a picture of a product.
- By content it compares only the test file, or for a stage the files the stage replaces.
- Before the choice of a machine the same cut only orders the candidates (`🪜️lag`); it excludes nobody.

## Measured (`behind-by-reach.py`, 7 readings in 45 s, about 18:52; one short window)

| Machine | whole tree | coarse reach | narrow reach |
|---|---|---|---|
| m02, m11, m16, m20, m22 | 0 % | 100 % | 100 % |
| m14, m17 | 14 % | 100 % | 100 % |
| m08 | 0 % | 57 % | 100 % |
| m06, m18, m21 | 0 % | 0 % | 100 % |
| m07, m10, m15 | 0 % | 0 % | 0 % |

- Coarse: the repo product, all modules of the framework, files of the root folder.
- Narrow: the repo product's library, the modules process, schema and filesystem, files of the root folder.
- These figures are "covered at once", without the wait of 8 s, against the store's journal; the hub's own cut may be a little older.

## Proposal

1. The requester lowers its cut: per origin the position of the last change to a file the test can reach. The worker and its check stay as they are.
2. The reach is made of folders, not of single imports: the folders of all imports of the test, transitively, with everything below them. A test also reads case tables and folders by path; imports alone would miss them.
3. A test whose reach cannot be told, or that names the whole checkout (graph, snapshots, `git`), keeps today's full cut.
4. The changes between the lowered and the full cut are looked through; one of them inside the reach raises the cut again.

## The danger, and the guard against it

A test that reads outside its reach would run on an older file there and could pass wrongly. Guard: the worker reports nothing new, so the proof has to come first. Before the rule is used, run the test files of the repo library once on the hub with a reader that names every file opened, and compare with the computed reach. Files with a read outside keep the full cut. Without this proof the rule is not switched on.

## Beside it

"This replica has published no cut yet": one more look after a second (`🔌️client/🟦️.ts` 82 to 83).

## A whole hour, 18:56 to 19:56 (120 readings, 14 machines, `behind-by-reach.py`)

"At once", without the wait of 8 s, against the store's journal. Several landings fell into the hour.

| Machines ready at the same time | whole tree | coarse reach | narrow reach |
|---|---|---|---|
| median | 0 | 7 | 11 |
| lowest / highest | 0 / 7 | 0 / 10 | 0 / 13 |

| Machine | whole tree | coarse | narrow |
|---|---|---|---|
| m20 | 11 % | 78 % | 97 % |
| m17 | 9 % | 79 % | 98 % |
| m02 | 8 % | 72 % | 96 % |
| m22 | 7 % | 75 % | 97 % |
| m14 | 6 % | 80 % | 96 % |
| m11 | 2 % | 65 % | 96 % |
| m16 | 2 % | 59 % | 92 % |
| m08 | 0 % | 27 % | 87 % |
| m06 | 0 % | 10 % | 75 % |
| m21 | 0 % | 1 % | 54 % |
| m07 | 0 % | 1 % | 53 % |
| m18 | 0 % | 1 % | 45 % |
| m10 | 0 % | 0 % | 26 % |
| m15 | 0 % | 0 % | 0 % |

The short window of 18:52 was too kind to the slow machines: m18 and m21 had 100 % in the narrow reach there.
