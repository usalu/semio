# Hub Disappearance Attribution

At 22:20:18.400–18.821 UTC the live Hub anchors disappeared. The watcher in `🗑️generated/hub-anchor-active-watch-13.log` records path observations and a process census, not the process that issued a removal. The subsequently recovered Hub sources came from a verified managed physical cut.

The local replica log at `~/Library/Logs/semio-fleet-replica.log` reports one applied change at 22:20:18.905 and a follow turn ending at 22:20:19.020. Neither aggregate entry identifies a path, operation, origin or writer. Its timing overlaps the disappearance but does not attribute it. A bounded literal search of mounted origin segment JSONL records for the exact `🌎️hub` ancestor path returned no matching record (`20261220T223117312Z-77794-qp26hj`); this does not exclude operations on child paths, older operations applied later, another storage mechanism or a local filesystem actor. Earlier 17:21:44 recurrence happened while replica synchronization was deliberately paused, with no apply record at that time, so one overlapping replica turn does not establish a common cause.

The prior capture audit found separate retained source roots and owned staging cleanup; it did not identify a live Hub writer. The available evidence does not justify a causal fix or a claim that the replica performed the recursive removal. Reliable attribution needs a time-bound record binding the exact filesystem operation and target path to the issuing process, or an equivalent authenticated per-path apply or cleanup receipt. The existing watcher and aggregate replica events do not provide this. No permission-free native writer-attribution facility has been established here; adding another path watcher or an argument-bearing process census would not prove the writer. Replica mode and production files were not changed during this audit.

At 22:40:59.239 the watcher in `🗑️generated/hub-anchor-active-watch-14.log` observed both Cargo anchors absent while the Puzzle project remained; by 22:40:59.663 all three were absent. The replica log records a slow follow turn ending at 22:40:59.878 but no aggregate applied event from 22:40:50 through 22:41:28. The process census includes the replica and competing processes, but no unlink syscall or responsible process. A mounted origin-segment scan found no Hub child-path event with HLC from 22:40:40 to 22:41:30 (`20261220T224248470Z-8566-ntkemv`). HLC time is an origin timestamp, not an apply timestamp; this does not exclude delayed operations or a local writer. These records corroborate another disappearance, not a path-level replica operation or actor.

## Sixth disappearance

Watch 15 observed all three Hub anchors absent at 23:00:47.093 UTC. The bounded local log scan found one aggregate apply entry at 23:00:42.430 UTC and timing entries around the loss (20261220T232005160Z-99099-c20ee7). These entries contain no path-level operation or writer, so they do not establish attribution. The recovered filesystem inventory matched all 2,502 independent hashes (20261220T230346709Z-54682-egufeh).

## Seventh disappearance

Watch 17 first saw all Hub anchors absent at 23:23:47.770 UTC. The local replica log records one aggregate apply entry at 23:23:42.158 UTC and a nearby timing entry, without naming a path or writer (20261220T233005866Z-33804-rbzse7). The source is still unconfirmed. Independent verification matched all 2,502 restored source hashes (20261220T232955523Z-33171-nyp66a).

## Eighth disappearance

Watch 19 first saw all Hub anchors absent at 23:56:44.425 UTC (20261220T235805309Z-19522-4dwngi). The simultaneous Play cut failed at project resolution because Puzzle was absent. The available path observations do not identify a writer. Independent restoration verification matched all 2,502 hashes (20261220T235856042Z-21483-w41lgb).
