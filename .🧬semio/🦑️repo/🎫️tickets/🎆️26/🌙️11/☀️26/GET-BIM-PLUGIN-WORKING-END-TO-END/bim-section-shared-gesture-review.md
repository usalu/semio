# Section pointer memo handoff

Additive exact review SHA-256 7df48fb508c3c48497a45d8caf7238f953dedf50db0ebe7ec7c8b0969cff916b; objects under `🗑️generated/section-shared-gesture-objects`. It applies after the 39-row release owner object and am/01 gesture session.

A current, nonfaulted, stamped Section pointer stores its pick in the existing gesture memo using a key containing the full committed revision, view and the exact hide, isolate, option and workset inputs. The folded identity remains an outer memo selector but cannot alias two distinct full-revision keys. Faulted and provisional reads build without admitting a shared entry. Context picking now uses the owner's existing lent cache.

`gestures::with_section_pick(instance, &revision, view, config, read)` reads that pointer-owned pick under the owner borrow; the callback receives only a borrowed pick, so the pick Arc cannot escape the owner. It returns None for a cache miss or busy owner. The callback must be short, avoid owner reentry and return owned bounded results; construct or serialize outline pages after returning. Only current, nonfaulted render reads with the matching committed revision may call it.

The neutral fixture includes two distinct full revisions with identical folded identities. SQLite and AJV validated the collision and exact visibility/view matching. The staged Rust test covers memo lookup, collision and visibility. Tree-sitter parsed all three Rust postimages. No Rust compiler, mounted pointer/render test or lifecycle proof ran.

This is a pointer-first partial: it cannot seed a cold render, does not retain an OutlineIndex, and does not make existing Memo lookup, synchronous pick construction, invalidation, or close retirement bounded. No new retained owner was introduced. A funded shared producer and retirement lifecycle remain necessary for full Section publication.
