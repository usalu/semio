# Release disk-space investigation

No additional cache is established as safe to remove. The prior recovery note records eight already removed caches; the managed retired-cache dry run found no candidates, and the 4.7 GiB CAS was pinned or held. The 9.7 GiB `/Users/ueli/t/sourcing/build` has uncertain current ownership and may support concurrent Sourcing work, so it is not a removal candidate. The active native run and its nested capacity request must remain undisturbed.

A read-only managed cache and lease status query was requested, but had not returned at the time of this note. No files were deleted.
