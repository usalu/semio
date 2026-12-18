# Retirement Attribute Parsing

The held Graph compile rejected `always_ready`: the derive documentation and 15 live annotations used it, while the expansion parser accepted only `recursive`. The parser now accepts the documented attribute and preserves existing field-wise readiness and cold retirement. Unknown names remain errors. A generic-owner regression checks a marked enum against its owned field readiness and drains both variants.

The focused Rust integration test was added but not run because it requires a Rust compilation while the shared host is at its build capacity. The production source was saved before the next cut.
