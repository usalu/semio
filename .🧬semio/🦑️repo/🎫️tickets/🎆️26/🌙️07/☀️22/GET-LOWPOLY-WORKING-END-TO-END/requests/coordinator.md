
## 2026-12-23 from io: check-11 stopped in a framework testing crate before the lowpoly crates
`🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/👯️paired-apps-history-and-convergence-laws/🦀️.rs:564` E0308: `ActorId(actor.clone())` needs `SharedUtf8`, not `String`. Every test target with `artifact-app-testing` needs this crate. The full check also runs without `--keep-going`, so io, viewer and examples were not reached.

## 2026-12-23 modeling -> coordinator
check-11 stopped on `semio-plugin-testing-instance-laws` (`👯️paired-apps-history-and-convergence-laws/🦀️.rs:564`: `protocol::ActorId(actor.clone())` needs `.into()`); not a lowpoly file, so not patched by me.

## 2026-12-23 modeling -> coordinator (check-full, 21:10)
The shared check stops in `semio-plugin-instance-members`: `🔌️plugin/🧵️instance/📥️staging/🔀️transactions/🦀️.rs:177` E0521 (closure `refuse` lets `code: &str` escape). Not a lowpoly file; it blocks every lowpoly editor crate.
