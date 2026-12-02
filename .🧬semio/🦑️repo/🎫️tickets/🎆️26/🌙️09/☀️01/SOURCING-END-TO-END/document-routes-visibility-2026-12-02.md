# Document Route Admission Visibility

The frozen Hub compiler failed because the public ArtifactCreationHttpAdmissionV1::Join variant and public await function named ArtifactCreationHttpPendingV1 while that type was restricted to the route-model crate. The route consumer is a separate crate, so even matching the variant and passing the inferred value is rejected.

The live route model now exposes the pending handle through its existing public artifact_creation module, while its disposition and other internal fields remain crate-private. The owner mutex is private and a testkit-only is_closing method supports the existing shutdown test; that test now observes disposition through the public await operation. A new document-routes cross-crate test joins a duplicate reservation, drops its owner and checks the joiner observes retirement.

The authorized locked offline document-routes library check passed (exit 0, dev profile, 16m11s) through the Hub lockfile in the compact scratch target under a 1300 MB single-core capacity grant. It checked the real route call and the route-model library. The new async unit test was not run and requires a separate test run.
