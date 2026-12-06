# Physical headroom for offline Cargo.lock updates

The optimized 623-input Stage check timed out after 360 seconds. Its child repeatedly observed 2.4–2.7 GiB of free space while waiting for the 4 GiB compilation allocation. The requested operation was an offline workspace lockfile update.

The dependency owner now classifies the exact Stage update grammar declared in its schema. It uses the existing 1 MiB publication metadata allowance at the physical shared-writer gate. The original workspace reservation, registry reader, configuration selection, retained operation, maintenance exclusion, cancellation and free-space checks remain active. Compilation, online updates, unrecognized options, multiple inputs and argument delimiters retain their original admission. The Cargo callback receives the actual control issued by its writer. Both language catalogs now display operation requirements with units appropriate to the requested size.

Nine language-neutral cases passed 18 assertions with Ajv as an independent argument validator. A 32 MiB physical macOS image fixture wrote 12 MiB before admission, independently measured free space with Python statvfs, proved it was below the 24 MiB compiler allocation and above the 1 MiB metadata requirement, then wrote under the issued metadata writer. The existing physical compiler refusal fixture passed separately, including the independent SQLite writer observation. The managed four-root typecheck completed with exit 0. The changed-lock public CLI is tracked separately.

[Physical metadata admission](🗑️generated/routes/physical-offline-headroom.log) · [Physical compiler refusal](🗑️generated/routes/physical-offline-compile-refusal.log) · [Source hashes](🗑️generated/routes/offline-lock-headroom-materials.json)

The optimized 643-input source subsequently passed public Stage in 6.594 seconds with 2.80 GB free on the Rust volume, below the 4 GiB compilation floor. Six diagnostics arrived before child exit. Independently issued pinned Cargo produced the same staged Cargo.lock and the original source remained unchanged. A synthetic broken TypeScript record was present, but its consumption by the child was not independently observed.

[Optimized Stage](🗑️generated/routes/stage-mounted-08036.stdout) · [Measured storage](🗑️generated/routes/stage-mounted-08036.space.json)
