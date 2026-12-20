# Component Scheduler Audit

The scheduler-cut tests named a removed driver helper. The current component driver selects and checks the scheduler through `nativeBuildSchedulerInputRequestV1` and `requireNativeBuildSchedulerCompatibilityV1` in the native-build component-pass owner. The updated tests exercise those functions directly for prepared and ordinary sources, ensure the registry input matches preflight and require a mismatched protocol to fail without switching sources.

The snapshot lock scope still fell back to an unscoped roster for missing, empty or dependent plans. Its optional typed fallback callback now reports the bounded cause without changing the selected roster.

The scheduler-cut and run-source suites passed together with seven tests and 72 assertions. The parent driver's Cargo preparation custody changes were preserved.
