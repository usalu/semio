# Actor Export Investigation

The GIS3D compiler log reports E0432 for the causal facade re-export of `canonical_envelope_actor`. The symbol has no implementation or runtime callers in the checkout; its only other references are in an unregistered unit test.

The real actor selection is in `replication/🔗️causal/🦀️.rs`, in `mutation_envelopes_from_edit_since`: it selects the metadata author, then the operation author, then the edit actor, and finally `unknown`. The existing causal public test exercises metadata and edit fallback through envelope conversion. The detached test instead targets a nonexistent string helper, so the stale facade export was removed without introducing a second implementation.

The compiler log predates the fix. A targeted compilation was not started because native builds are active and repository capacity admission was unavailable during the investigation.
