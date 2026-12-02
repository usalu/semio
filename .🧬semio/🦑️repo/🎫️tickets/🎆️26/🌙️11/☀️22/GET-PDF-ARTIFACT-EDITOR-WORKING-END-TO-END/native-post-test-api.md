# Native Post Test API

The grouped native OS snapshot `c25680cb3f9d` failed compiling the post custody test because the current external post crate uses `run_native` and its receiving control; its old `run` method no longer exists. The projection-drive test helper was hidden behind the dependency crate own `cfg(test)` and also forwarded no mode to the now mode-dependent underlying method. Production `select` already supplies the mode, so these failures do not show a production projection defect.

The retained test-support helper now forwards the actual mode and is visible under the already enabled test-support feature. The language-neutral `post-turns.json` law now drives capture, projection and close through `run_native`, including retained receipt recovery, verifies original and mutable reads and return of the original candidate, and checks that a projection completing before the enclosing receipt settles remains owned by that receipt. The separate `post-cancellation.json` law already exercises cancellation and an underfunded transfer.

No Cargo or browser was run in this delegated task. Compilation and the native test execution remain to be verified by the coordinating agent against live sources.
