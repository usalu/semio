# Play Norm release acceptance wiring review

The new target lists the three release pipeline prerequisites as ordinary `dependsOn`, plus browser dependencies. Its driver reads the existing `build` release pipeline metadata, publishes the pages, passes the returned cohort digest to `withPublishedPlayPagesV1`, and performs verification and browser execution inside the same cohort reader. The reader checks the exact digest and holds the shared cohort and family readers for both consumers. The Norm route helper checks held source before and after the browser, passes its leased control signal and Original transport to the owned child, and stops its server in `finally`.

Two issues need coordination:

- The existing live `test-release-norm-routes` path now calls the full held build source assertion whenever its repository root differs from its original root. Previously the second check compared only shared checkout snapshot rows. This changes the existing reader and can refuse a partial caller snapshot missing release source paths. Keep the exact check for the new acceptance path and restore the intended existing live path behavior if that compatibility is required.
- The inherited `runBuildScript` cancellation wrapper installs SIGINT/SIGTERM handlers but discards the wrapper callback signal. Its abort cannot itself cancel the release driver or publisher. They receive invocation control separately; this review did not prove that the external runner always aborts that separate control for these signals.

The focused source and acceptance tests passed (8 tests, run `20261213T190620581Z-24040-4a904w`). They validate fixtures and source contracts, not actual build, cohort publication, browser execution, or signal delivery. No build was started and no source was changed in this review.
