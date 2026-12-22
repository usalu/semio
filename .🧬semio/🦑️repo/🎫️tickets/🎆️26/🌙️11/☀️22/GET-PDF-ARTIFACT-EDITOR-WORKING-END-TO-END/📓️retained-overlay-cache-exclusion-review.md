# Retained Overlay Cache Exclusion Review

Warm retry of retained cut 13ee575350f4 failed in the post-copy link walk with cut.playground-source-link-escapes-the-overlay-82ebf8. The error does not record the particular path. The retained root contains source-local .cache/w/06d252514f with 76 symlinks, including .attempts pointing to the absolute retained source path. When copied verbatim, that target escapes the overlay and is refused. The exact first offending link cannot be inferred.

The checkout snapshot schema excludes root .cache regardless of machine-state placement; capture and verification enforce root exclusions in checkout-snapshot/🟦️.ts at lines 391, 600, and 812. Of the declared excluded root entries only .cache exists in the retained root. The overlay copy filter checks the selected machine-state path, which differs from the source-local cache under Library placement. Excluding exactly the source-local root cache in addition to the selected machine-state path preserves tracked-source verification and the link refusal.

Both runs explicitly use the same retained digest. The retained branch in cut/🟦️.ts holds and verifies that digest and then creates the overlay. The published emitter pin does not select fresh lock settlement for a retained digest. This failure occurs before emitter verification, so it does not establish a pin-authority failure.
