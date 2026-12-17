# Child effect encapsulation candidate

child-effect-encapsulation.patch is a generated three-file unified diff, produced by prepare-child-effect-patch.py against the live sources without modifying them. It makes NativeReceivingChild.effect private, exposes an immutable effect_ref and scoped exclusive with_effect operation, and migrates the original field receiver and retained-outcome issuer tests. The scoped mutable operation preserves current behavior; it is deliberately not yet a tracked-mode fence. Any later tracker must reject this mutation route when tracked, or enforce at the underlying effect owner.

Read-only git apply --check through repo passed run 20261217T104004224Z-85781-lmwcx5. It proves the candidate matched those live bytes at that instant, not Rust compilation or complete repository-wide call coverage. Before applying, reread shared sources and regenerate/check the candidate. Run the existing genuine retained-outcome issuer selector and field receiver tests and source-boundary checks in an admitted lane; do not activate production or claim a multi-turn frontier. The existing direct-frontier schema and SQLite vectors specify future behavior and are not an implementation test.

## Narrow candidate

child-effect-encapsulation-narrow.patch supersedes the earlier candidate. Production code has only named child inspectors and a paid original-outcome transfer; it exposes no general mutable frame loan. Existing issuer tests use fixture_frame_mut only under the explicit issuer-fixture feature, enabled in the companion test crate dev-dependency. Cargo feature unification can expose this helper in a test build, so the subsequent actual effect-owned tracker must still fence all mutation even under this fixture feature; feature gating is not security authority. The patch also does not guard the named transfer yet and is not a frontier.

Read-only application check passed run 20261217T104137373Z-89033-qq4zn3. It remains uncompiled; regenerate from freshly read files, review all external caller diagnostics and run the actual field and retained-outcome issuer tests before applying or shipping. No live source changed.
