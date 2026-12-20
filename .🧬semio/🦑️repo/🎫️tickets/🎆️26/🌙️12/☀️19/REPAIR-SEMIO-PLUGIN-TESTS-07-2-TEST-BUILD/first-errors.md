# 🩹 First Errors of `semio-plugin-tests-07-2` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T22:32:24Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪡️tests-07-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-3/../../../../../🧪️tests/🧪️time-travel-part-1/🔄️opened-instance-edit-drafts-and-withdraw/🦀️.rs:41)

```text
error[E0599]: no method named `next` found for type `u64` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪡️tests-07-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-3/../../../../../🧪️tests/🧪️time-travel-part-1/🔄️opened-instance-edit-drafts-and-withdraw/🦀️.rs:41:75
    |
 41 |     assert_eq!(reader.child_composition.document_incarnation, incarnation.next().unwrap(), "head hydration changes incarnation");
    |                                                                           ^^^^
    |
help: there is a method `ne` with a similar name, but with different arguments
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/cmp.rs:275:5
    |
275 |     fn ne(&self, other: &Rhs) -> bool {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪡️tests-07-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-3/../../../../../🧪️tests/🧪️time-travel-part-1/🔄️opened-instance-edit-drafts-and-withdraw/🦀️.rs:46)

```text
error[E0599]: no method named `next` found for type `u64` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪡️tests-07-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-3/../../../../../🧪️tests/🧪️time-travel-part-1/🔄️opened-instance-edit-drafts-and-withdraw/🦀️.rs:46:75
    |
 46 |     assert_eq!(reader.child_composition.document_incarnation, after_first.next().unwrap(), "the same head still changes incarnation");
    |                                                                           ^^^^
    |
help: there is a method `ne` with a similar name, but with different arguments
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/cmp.rs:275:5
    |
275 |     fn ne(&self, other: &Rhs) -> bool {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
