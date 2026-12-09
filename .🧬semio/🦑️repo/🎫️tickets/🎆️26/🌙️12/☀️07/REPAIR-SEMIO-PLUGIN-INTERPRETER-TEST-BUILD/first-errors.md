# 🩹 First Errors of `semio-plugin-interpreter` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:54:27Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🚪️io/📤️checkpoint/🧪️tests/🦀️.rs:6)

```text
error[E0599]: no method named `close_retirement_recipient` found for struct `NativeEncodeControl<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🚪️io/📤️checkpoint/🧪️tests/🦀️.rs:6:1534
    |
  6 | ...size};while control.has_retirement_owner(){control.close_retirement_recipient(grant).unwrap();}drop(control);
    |                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `close_retirement_recipient_into` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🦀️.rs:132:5
    |
132 |     pub fn close_retirement_recipient_into<'repl...ment::OriginalRetirementFailure>,ValueError>{le...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🚪️io/📤️checkpoint/🧪️tests/🦀️.rs:9)

```text
error[E0599]: no method named `close_retirement_recipient` found for struct `NativeEncodeControl<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🚪️io/📤️checkpoint/🧪️tests/🦀️.rs:9:653
    |
  9 | ...pper);while control.has_retirement_owner(){control.close_retirement_recipient(grant).unwrap();}}
    |                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `close_retirement_recipient_into` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🦀️.rs:132:5
    |
132 |     pub fn close_retirement_recipient_into<'repl...ment::OriginalRetirementFailure>,ValueError>{le...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
