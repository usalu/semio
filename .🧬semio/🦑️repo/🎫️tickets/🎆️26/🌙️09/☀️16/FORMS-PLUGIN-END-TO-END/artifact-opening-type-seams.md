# Artifact opening type seams

Strict Shell audit `20261227T000222741Z-4473-hnifr9` reported two errors in artifact opening. The catalog passes the admitted renderer manifest to `descriptorIoEntries`, whose WeakMap is keyed by object identity but unnecessarily required a complete kernel manifest including `workflows`. The lookup and map now use the shared minimal `Pick<PluginManifest, "pluginId">` type, so the exact same admitted object reaches the existing WeakMap. No manifest copy or coercion is introduced.

The existing neutral IO route fixture now drives a real descriptor admission test. It checks that the original admitted manifest retrieves its entries while a distinct object with the same plugin ID retrieves none. The existing graphlib oracle remains in the suite. Run `20261227T001010584Z-49581-73s8b3` passed 21 tests.

The Shell state `TransientNotice` now declares the existing optional `held` flag. The rendering component already reads that flag and prevents timed dismissal, and the reducer withdraws a notice only when the ID matches. The existing real component suite passed 11 tests, including its held-work case, run `20261227T001045058Z-53029-mzl8jc`; the ticket wrapper imports the original test rather than copying source.

The project test-file gate was cancelled after waiting; light Vitest runs used the owner config for IO and the ticket wrapper for the component. Strict full Shell verification remains for the parent. No native build was started.
