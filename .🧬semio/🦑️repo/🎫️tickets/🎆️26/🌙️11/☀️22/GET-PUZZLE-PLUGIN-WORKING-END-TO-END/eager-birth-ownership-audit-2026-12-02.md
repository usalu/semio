# Eager Birth Ownership Audit

The current thread-local ledger records only an aggregate byte count. `original_lifecycle_step` and its effect variant call `settle_births` on every returned release; `StepContext::settle_original_birth` subtracts an arbitrary matching amount from the thread ledger and refunds any already posted release. The mounted test now establishes that an unrelated 8-byte release was physically made and quoted but disappeared from its Source receipt. Byte equality and thread identity do not establish allocation ownership.

There are twelve `record_original_birth` callsites in six producer families:

| Producer | Eager backing | Physical close route |
| --- | --- | --- |
| Replication causal DAG | Initial page tables and on-demand pages | `close_backing_step` reports the selected backing's released bytes; Store owned closure forwards that progress. |
| Plugin ownership | Growing deque, fixed registry backing and on-demand registry pages | `release_empty_backing` and registry `close_empty_backing_step` quote and report physical releases. |
| Child member registry | Page table and on-demand child pages | `EmptyBacking::release` uses `release_empty_backing` with the selected page/table quote. |
| Store displaced retirements | Initial deque backing | Store resident backing `close_deque` returns its selected release. |
| Store prefix ring | Two independent constructors record their initial vector backing | Store resident backing `close_vec` returns the physical release. |
| Edit message ledger | Eager slot pages and fixed index arrays | Its message retirement quotes and returns each page and array release. |

These are candidates for settlement only when the exact eagerly born allocation is released; the close methods already report physical progress, so a generic release cannot be assumed to belong to one. Separately, `ArtifactFixedRegistry::admit_backing_granted` allocates under the actual grant and directly reports `retained_capacity_bytes`; its backing must remain Source-accounted and must not consume an unrelated eager mark. A dynamically grown deque records the net capacity increase, whereas a reallocation may physically release the old backing and create a new one; a scalar net balance cannot identify either event.

Replace anonymous ambient matching with explicit birth custody tied to each physical backing and its funding provenance. The birth owner creates an identity-bearing, nonforgeable ticket for an eager allocation; its exact physical release or replacement consumes that ticket once and explicitly communicates the eligible amount to the accounting owner. A directly admitted backing carries Source-funded provenance and never uses an eager ticket. Moves, page tables and partial closes retain their tickets alongside their actual backing; a realloc accounts for old and new allocations separately. The generic lifecycle wrapper forwards physical progress unchanged unless it receives this explicit matching settlement witness. Preserve cancellation and denied-grant custody, exact physical heap observation, and per-Source budget accounting without double refund.

Regression coverage should interleave an eager owner with an unrelated Source-funded allocation, free each in both orders, and verify exact allocation/release receipts and separate outstanding tickets. Include equal-sized backings, partial page close, dynamic growth/reallocation, nested close, cancellation and ownership movement between threads. The existing ambient-ledger tests exercise arithmetic only and cannot establish allocation identity. This is a source inventory and design recommendation; no production edits or builds were made.
