# Image Drain Schema Evidence

The live drain source reads Rule.const.partitions as a sequential queue order, filters to born images with positive bounds, and runs its queue one image at a time under cancellable exclusive resource custody. Its real port returns drained after acquiring and releasing the lease or busy on a bounded timeout; cancellation and non-timeout errors propagate. Its type explicitly excludes absent from schema Outcome.enum, so absent is not a queued result.

The sibling cache collector explicitly uses graph, rust, products, dependencies as the four eligible pressure-retirement partitions in that order. This corroborates the proposed Rule order; it is not a recovered copy of the drain schema. The one available replica conflict in the drain path, d3213f92103c914027ff67ec2b191ccffb3554c8d6c7542b941daffff3261b3e, is a different earlier implementation and does not contain this order. The exact schema was absent from available short checkout cuts.

The ticket fake-port fixture tests this ordering, born and positive filtering, mixed drained/busy results, no-eligible behavior, and cancellation before queue. The production-helper test was red solely because the schema was absent (run 20261213T030853936Z-57728-1n1sqj); the independent SQLite ordering oracle passed three cases (run 20261213T030853921Z-57727-l060jz). No live queue, image, or storage operation was started.

After the separate schema restoration, the actual drain helper and fake ports passed 2 tests and 14 assertions (run 20261213T030943375Z-58266-hjnmy5), including pre-cancel no queue.
