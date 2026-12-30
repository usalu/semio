# Flow Rust inline module paths

The flagged ten paths are present when the nested inline module `#[path]` prefixes in Flow artifact `🚪️io/🦀️.rs` are applied: one under `📝️text/📸️snapshot`, one under `💾️binary/📸️snapshot`, and eight under `🪶️sqlite/📸️snapshot`. The three literal SQL resources referenced by those SQLite modules also exist. The production browser facade depends on the Flow artifact facade and its document crate, whose VCS module includes this IO module.

The broad scan resolved the inner attributes against the IO root and therefore reported false positives. No production source was restored and no compilation was run; this is source-path evidence, not proof of a successful Rust build.
