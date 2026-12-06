# Actor Input Wire Compile Audit

## Observed compile data

The supervising agent observed Cargo owner PID 23408 progress from 719 to 728 artifacts. Rustc PID 42275, compiling `semio_plugin_actor_input_wire`, was sampled at 1:54 elapsed, 97.3% CPU and 731,104 KiB RSS. The same owner peaked at 6,058 MB; that is the whole owner's peak, not this rustc's RSS. The wire unit subsequently emitted a non-fresh artifact and PID 42275 exited. The earlier decoder growth of 169 MB is a separate observation, not a wire measurement. No rustc phase breakdown or attribution to individual functions was captured.

## Production layout

The package manifest is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/📡️wire/📦️packages/🦀️rust/Cargo.toml`; its library root is `../../🦀️.rs`. The library compiles all of `🌀️empty-poll.rs`, `🌀️poll-wire.rs`, `🚪️ordinary-open.rs`, `🪪️lifecycle-ack.rs`, and `🛬️decode.rs` together. The first three public paths implement canonical Poll variants, sharing lexical helpers in poll-wire. The decode module defines just three non-generic wrappers calling generic close operations for `OriginalJsonOutputSource<ActorInput>`, with owned retirement for `ActorInput` and `OriginalJobSource`. Decoder is a distinct crate with a two-branch wrapper invoking generic receive/take on the same actor input type. Test modules are cfg(test), so source size including those tests is not direct evidence of this production compile's workload.

## Inference and next measurement

Generic close/retirement instantiation over large owned types is a plausible contributor, but source inspection cannot establish which function, metadata load, code generation, or profile setting caused the elapsed time or RSS. The smallest bounded experiment is to isolate the three close wrappers in a separate production crate while keeping their concrete API and call sites, then compare fresh same-profile per-rustc peak RSS and elapsed time, total build elapsed and owner peak, and check the existing decode/retirement behavior. Merely moving a module to another file does not create a compiler-unit boundary; moving the wrappers into the already measured decoder would shift or combine work rather than demonstrate a reduction. Splitting may duplicate generic work or raise concurrent owner memory, and should not be adopted without measurement. No production changes, builds, or process changes were made in this audit.
