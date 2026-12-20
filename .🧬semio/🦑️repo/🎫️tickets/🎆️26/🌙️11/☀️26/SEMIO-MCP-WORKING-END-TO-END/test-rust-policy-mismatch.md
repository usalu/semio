# Test-rust policy mismatch

The current live `🏗️build/🦀️test-rust/🔣️.json` declares `texts.retainedRefused` in English and German. Its adjacent schema's closed `definitions.Policy.properties.texts` does not permit that field. The `🟦️.ts` module validates the policy at initialization and throws `test-rust.test-rust-policy-violates-its-schema` on any error.

A read-only registered light Bun probe applied the real repository subset validator directly to the live policy and schema; it returned `/texts/retainedRefused is not allowed`. Independent Ajv validation also rejected the same live policy. This is a genuine live mismatch, not solely evidence of a stale sealed consumer. It does not by itself establish which captured generation the delegated collector loaded. No source was edited and no test-rust or Cargo job was launched.

The schema now requires `retainedRefused` as the existing bilingual `Text` type. The focused test first reproduced the refusal, then passed with the repository validator and independent Ajv: one test, eight assertions, covering the live policy, missing text, missing German, and an unknown field. No Cargo compilation was launched.
