# Products Image Retirement on December 16

The fleet mesh collector removed the products backing image while the retained PDF playground had a live shared `product-producer` lease. This erased the first two renderer publications while the graph compiler was working from the separate Rust image.

The local mesh gate received `collect` from `g1-m20` at 00:06:14.184 UTC. The macOS disk images service detached disk 22 at 00:06:14.680. The local mesh collector recorded `p` as removing at 00:06:14.682 and removed at 00:06:14.683, reporting 35,278,848 bytes reclaimed and 22.76 GiB free against the reclaim trigger of 28 GiB. The records are in `gate.jsonl` and `collect.jsonl` in the local installed mesh directory. The old gate checked modification time, mounts and open files but performed no lease operation.

The bootstrap mesh now leaves the products image and its lease catalog image under the repository cache owner's custody. Its collect result reports these two images as held in English and German. The existing managed cache collector and budget paths own retirement. Other eligible images still follow the gate's age, open-file and detach checks. Boot recovery also checks the mounted lease catalog before it detaches a declared image and acquires the products producer lease and fixed-image lease through the detach when recovering products.

The new fixture first failed because the old collector reported that it had removed the products image. The final managed Bun run passed 13 tests and 117 assertions, including the case that keeps products and leases without an open file and still detaches and removes a neighboring eligible image. The regression checks the protected names against the canonical cache budget, then exercises a portable input fixture and fake mounts. The separate installed-code check ran under managed Node v24.15.0 and observed the two retained backings and the correctly removed stray backing.

Gate version 11 was installed on the local machine through the same local gate installer used by mesh provisioning. This updated the copied code and import closure. The existing runtime, listener and membership were left in use. The normal installed entry loaded its schema, and the Node fixture imported that same installed copy. Launching the gate for a new request reads the installed program. No real image was touched by either check.

Repository test receipts include `20261216T003358191Z-9370-9cfesv` for the expected failure, `20261216T004248420Z-48029-eeo1lm` for the passing managed Bun tests, `20261216T003600457Z-14870-sfao2q` for local activation, and `20261216T003703490Z-18253-ksui95` for the installed Node witness. See also [the producer and boot lease tests](📓️product-lifetime-gap-1215.md).

The mesh bootstrap decisions use a fixture shared by TypeScript, Rust and a Python oracle. The fixture now checks that version 10 requests an upgrade, version 11 can satisfy readiness, and version 12 is accepted. Six managed Bun tests and 52 assertions, including the independent Python oracle, passed in `20261216T004027280Z-37370-ouokbl`.

The independent SQLite 3.50.4 witness derived the managed image names from the canonical repository budget and produced the same three retention, backing and detach verdicts as the installed Node run. Its managed Python receipt is `20261216T004616881Z-56637-7ppcg5`.
