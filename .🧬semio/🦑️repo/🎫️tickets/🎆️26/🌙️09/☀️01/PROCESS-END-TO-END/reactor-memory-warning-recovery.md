# Reactor memory-warning test recovery

The authored consumer 🔦️more-work-sources-and-tracing/🦀️.rs declares #[cfg(test)] followed by #[path = "../🧪️tests/🧮️memory-warning/🦀️.rs"] mod memory_warning_tests. The module is unconditional within that test configuration and not a generated schema output. It does not participate in ordinary non-test Release compilation.

Authenticated fleet mesh reads from g1-m21, g1-m15 and g1-m07 supplied the same consumer SHA-256 9cc2d6b46a6cfd4c3e5d482157c2f241201a6644166776beb8d5187204a0fa52, matching the live consumer, and the same 852-byte module SHA-256 c4d885358d34fe0b911a132ed7a22fb5b3af78d127878c9ba2f02ba44dea3ac0. g1-m11 supplied the same module but a different consumer. The live consumer and candidate hashes were rechecked immediately before exclusive creation of 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧪️tests/🧮️memory-warning/🦀️.rs.

The recovered module itself includes 🔣️.json, absent locally. g1-m21 supplied a candidate, but it was not restored because this task authorizes only the module. The test therefore remains blocked on that fixture. Rustfmt syntax check via repo tools exec --light rustup (run 20261228T151600134Z-51999-mwbtdq) waited for capacity behind the canonical Release and was cancelled; no syntax or test pass is claimed. No native build ran.

## Fixture recovery

The matching g1-m21 authenticated mesh read supplied the 1,717-byte fixture SHA-256 dce0dcc4cde01efb7944aa2c61a689f9b14238bfcd697da212e07b99bf8c216b; g1-m15 and g1-m07 lacked it. The restored test and live consumer still matched their recorded hashes, and the fixture was absent immediately before exclusive creation. JSON parsed with the six exact named cases. An independent numeric check confirmed ceiling and percentages, witness growth and once-only conditions, and both expected message strings. No Rustfmt, native build or Rust test was run for this follow-up.
