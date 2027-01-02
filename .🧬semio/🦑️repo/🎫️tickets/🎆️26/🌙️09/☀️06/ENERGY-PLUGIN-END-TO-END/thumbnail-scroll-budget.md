# Thumbnail read budget across scrolling

The Document Library capped reads inside each visible-effect lifetime. A row reentering the viewport therefore started with an empty counter even when its previous reads were still outstanding. Seven rapid viewport entries for one row produced seven unfinished reads in `20270101T054506025Z-90635-un0xyn`.

The thumbnail row now lives beside the thumbnail policy and retains its two-read budget across visibility changes. Finishing an old read frees its slot and wakes only the currently visible lifecycle. Results from a hidden or earlier lifecycle remain ineligible to create image URLs. An invisible or unmounted row does not start a replacement read.

The neutral fixture specifies seven viewport entries, a maximum of two unfinished reads and distinct obsolete and current SVG results. SQLite independently verified the admission bound in `20270101T054538420Z-91786-rw00uu`. The real mounted thumbnail row keeps two reads in flight, starts the next eligible read after a slot frees, and publishes only the current SVG. The thumbnail renderer and saved-preview suites passed 41 tests in `20270101T054538436Z-91785-84mcnn`. The full Energy and site-publisher source-cut check passed in `20270101T054538424Z-91784-81vrvm`.

The broad Document Library component suite failed before discovery because the shared solid-cut tree imports a missing sphere-difference module. The mounted thumbnail-row test exercises the same row now imported by the Library. [Missing solid-cut source audit](sphere-difference-missing-20270101.md) Full candidate browser behavior remains pending.
