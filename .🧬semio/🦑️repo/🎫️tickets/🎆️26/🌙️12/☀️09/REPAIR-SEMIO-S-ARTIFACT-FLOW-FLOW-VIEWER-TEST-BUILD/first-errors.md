# 🩹 First Errors of `semio-s-artifact-flow-flow-viewer` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././../../🧪️tests/🔬️unit/🦀️.rs:41)

```text
error[E0432]: unresolved import `semio_plugin_reactor_app`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././../../🧪️tests/🔬️unit/🦀️.rs:41:5
   |
41 | use semio_plugin_reactor_app::__semio_dispatch_PluginApp;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_reactor_app`
   |
   = help: if you wanted to use a crate named `semio_plugin_reactor_app`, use `cargo add semio_plugin_reactor_app` to add it to your `Cargo.toml`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:71)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:71:21
   |
71 |     assert!(session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN), "a window that has never ticked owes its first hop");
   |                     ^^^^^^^^^^^^^^^^^^^^----------------------- argument #2 of type `RetainedCloneGrant` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../⏱️eval-session/🔒️window-tick-latch/🦀️.rs:62:12
   |
62 |     pub fn arm_owed_window_tick(&mut self, window_id: &str,grant:RetainedCloneGrant) -> Result<(bool,RetainedCloneProgress),ValueErr...
   |            ^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
71 |     assert!(session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN, /* RetainedCloneGrant */), "a window that has never ticked owes its first hop");
   |                                                               ++++++++++++++++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:71)

```text
error[E0600]: cannot apply unary operator `!` to type `Result<(bool, RetainedCloneProgress), JsonBorrowError>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:71:5
    |
 71 |     assert!(session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN), "a window that has never ticked owes its first hop");
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
    |
note: `Result<(bool, RetainedCloneProgress), JsonBorrowError>` does not implement `Not`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/result.rs:557:1
    |
557 | pub enum Result<T, E> {
    | ^^^^^^^^^^^^^^^^^^^^^ `Result<(bool, RetainedCloneProgress), JsonBorrowError>` is defined in another crate
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:72)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:72:22
   |
72 |     assert!(!session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN), "a window whose hop is already armed owes no second");
   |                      ^^^^^^^^^^^^^^^^^^^^----------------------- argument #2 of type `RetainedCloneGrant` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../⏱️eval-session/🔒️window-tick-latch/🦀️.rs:62:12
   |
62 |     pub fn arm_owed_window_tick(&mut self, window_id: &str,grant:RetainedCloneGrant) -> Result<(bool,RetainedCloneProgress),ValueErr...
   |            ^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
72 |     assert!(!session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN, /* RetainedCloneGrant */), "a window whose hop is already armed owes no second");
   |                                                                ++++++++++++++++++++++++++
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:72)

```text
error[E0600]: cannot apply unary operator `!` to type `Result<(bool, RetainedCloneProgress), JsonBorrowError>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:72:13
    |
 72 |     assert!(!session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN), "a window whose hop is already armed owes no second");
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
    |
note: `Result<(bool, RetainedCloneProgress), JsonBorrowError>` does not implement `Not`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/result.rs:557:1
    |
557 | pub enum Result<T, E> {
    | ^^^^^^^^^^^^^^^^^^^^^ `Result<(bool, RetainedCloneProgress), JsonBorrowError>` is defined in another crate
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:73)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:73:21
   |
73 |     assert!(session.arm_owed_window_tick("flow-main-2"), "a second window owes its own first hop");
   |                     ^^^^^^^^^^^^^^^^^^^^--------------- argument #2 of type `RetainedCloneGrant` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../⏱️eval-session/🔒️window-tick-latch/🦀️.rs:62:12
   |
62 |     pub fn arm_owed_window_tick(&mut self, window_id: &str,grant:RetainedCloneGrant) -> Result<(bool,RetainedCloneProgress),ValueErr...
   |            ^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
73 |     assert!(session.arm_owed_window_tick("flow-main-2", /* RetainedCloneGrant */), "a second window owes its own first hop");
   |                                                       ++++++++++++++++++++++++++
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:73)

```text
error[E0600]: cannot apply unary operator `!` to type `Result<(bool, RetainedCloneProgress), JsonBorrowError>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:73:5
    |
 73 |     assert!(session.arm_owed_window_tick("flow-main-2"), "a second window owes its own first hop");
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot apply unary operator `!`
    |
note: `Result<(bool, RetainedCloneProgress), JsonBorrowError>` does not implement `Not`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/result.rs:557:1
    |
557 | pub enum Result<T, E> {
    | ^^^^^^^^^^^^^^^^^^^^^ `Result<(bool, RetainedCloneProgress), JsonBorrowError>` is defined in another crate
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:74)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/././././../../../✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs:74:13
   |
74 |     session.begin_window_tick(FLOW_PLAY_WINDOW_MAIN);
   |             ^^^^^^^^^^^^^^^^^----------------------- argument #2 of type `RetainedCloneGrant` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../⏱️eval-session/🔒️window-tick-latch/🦀️.rs:67:12
   |
67 |     pub fn begin_window_tick(&mut self, window_id: &str,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError> {self.be...
   |            ^^^^^^^^^^^^^^^^^
help: provide the argument
   |
74 |     session.begin_window_tick(FLOW_PLAY_WINDOW_MAIN, /* RetainedCloneGrant */);
   |                                                    ++++++++++++++++++++++++++
```
