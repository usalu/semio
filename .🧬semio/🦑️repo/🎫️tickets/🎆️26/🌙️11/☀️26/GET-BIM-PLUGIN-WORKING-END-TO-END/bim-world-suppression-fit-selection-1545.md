# BIM Fit View during transient instance rendering

January 1, 2027, 15:45 UTC

The 3D renderer suppresses a merged original when it draws the same BIM instance separately for a component transform or gumball interaction. Fit View still counted the original slot's geometry bounds. When the displayed object moved from X = 100 to X = 1, the drawn scene should end at X = 3, but the merged group still returned X = 101. Exact-source Three.js reproduction `20270101T154246256Z-35424-0i6gr2` failed at that comparison.

The selected renderer now refreshes each affected chunk once when suppression changes. The bounds include only its currently eligible slots, while the separately drawn object contributes from its new position. Restoring a slot restores its own bounds, suppressing the entire chunk leaves an empty box, and unchanged input triggers no bound rebuild. The [source-level audit](bim-world-suppressed-fit-audit.md) records the real merge class and Three.js expectations across these cases, including exact checks of picking and LOD source. The full renderer suite and mounted BIM viewport remain pending.

The [composer](bim-world-suppression-fit-release-compose.ts) verified the suppressed geometry stage against the 193-path parent, replaced the exact merge implementation and retained renderer test, and added two neutral fixture files. Managed run `20270101T154355543Z-41765-027o54` issued the selected 195-path review `560c8921a78a7dffadd3ee7a69bc138a0ba8f439d7c3bec6e2e5847b30d9c70b` from stage `c9cd27828880fa18c703d1438b8e00b525b3744f77920539f8f0c9669f5ddcd4`. The current waiting follower `20270101T154438365Z-45837-uxd541` acknowledges the exact new review. The previous follower released only its waiting lease and exited 130.

- Selected-source regression `20270101T154512671Z-48952-usl4vs` passed 73 tests and 610 assertions, including both Fit View defects, keyboard and drag behavior, IFC previews, outlined selection, schedule and promotion gates.
- Isolated browser source preflight `20270101T154512671Z-48953-zt00s6` resolved the new review. Schedule gate `20270101T154512671Z-48954-jg1rn1` still awaits the repaired 1739 source.
- Authoritative live check `20270101T154532414Z-50898-3eum27` observed the BIM bridge waiting at stage five of nine and the isolated browser waiting for host recovery. Native, mounted browser, speed, upgrade and install evidence remain pending. The [Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) returned clean status in `20270101T154512661Z-48951-1kto6v`.

The local process census `20270101T154019859Z-21796-kxr564` found no zombie processes and observed about 2.9 GiB resident in the active system FSEvents daemon. The system memory-map probe `20270101T154225380Z-33448-4ez4zv` could not inspect its private footprint with current privileges. This does not establish an orphan process or relief for the queued requests. The daemon and native jobs were left to their owners.
