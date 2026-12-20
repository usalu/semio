# Mobile and Dispatch Audit

- Android targets invoke `gradle` (or `gradle.bat` on Windows) directly; the Android directory has no Gradle wrapper. They therefore require a separately installed Gradle on PATH, as the console README acknowledges. This does not meet zero-touch setup.
- iOS targets require locally installed Xcode / Swift; the README explicitly documents Xcode. Android additionally requires a local Android SDK and JDK.
- The mobile script's process imports resolve to existing framework files. Its referenced Swift source, contract test, Xcode project, Android project and test fixtures exist.
- The launcher maps `repo dashboard` to `@semio-tech/repo-dashboard-rs:run` and forwards remaining arguments. This was a source-only audit; no builds or dashboard processes were run.
