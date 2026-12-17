# Scoped GC Housekeeping Audit

The scoped run `20261211T010631552Z-83729-ot7k8l` delegated removal of three remote-execution blobs, reported zero generic targets, then attempted dependencies-image compaction, which returned lease-timeout. The active guest was not changed during this inspection.

The area selector filters the generic collector and delegates by area (`🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts:452–457`; `⌨️command/🟦️.ts:300–306`). The remote-execution-worker area belongs to dependencies. Selected-area collections deliberately map selected areas to whole containing images (`⌨️command/🟦️.ts:205–209, 431–438`) and try selected image retirement, refresh, and compaction (lines 352–407). Thus this attempt is expected implementation behavior, not a generic target-filter failure; it is broader than deleting entries of the selected area and is not conditioned on generic removals.

The same image phase also calls global orphan image and orphan state root sweeps (lines 374–389), independently of the selected image list. Their own ownership and liveness checks still govern their actions. A scoped dry-run does not run or preview this image phase: line 437 explicitly excludes dry runs. Accordingly dry-run `20261211T010656171Z-85010-y5pq4l` proves the planned blob selection, not the full side effects of its apply. Machine host-store collection and machine bounds are separately disabled when an area is selected (lines 146–147).

The area-to-image mapping has unit coverage in `🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts:541–547`; the listed examples do not cover the remote worker specifically, scoped dry-run parity, or selected collection orphan-sweep scope. This is a bounded source audit; no destructive GC or production edit was run.
