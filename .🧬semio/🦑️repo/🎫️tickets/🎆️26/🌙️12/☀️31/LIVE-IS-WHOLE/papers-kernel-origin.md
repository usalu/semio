# 🎠️ `semio-framework-kernel`: the backbone origin receives its decimals (31 December)

Stage `~/.local/share/semio/kernel-origin-receives-decimal-stage`, 3 files on live, `stage.json` sum `9b2f45df80de76ab77fcbbb56f75d8533a266ff2a87b8fcaf826034bccf8dedc`. Not compiled.

## Cause (read, and the log of g1-m17)

`BackboneEffectOrigin` has two `u64` fields with `value(with)`; the `NativeReceive` derive asks for a factory. Eight of the other errors follow from that. The log's `message/🦀️.rs:38` error (`origin` missing from the pattern) is already mended on live (17187a72).

## Mend

In `🎠️kernel/🦀️.rs`: `native_receive_with` on both fields; in `backbone_origin_decimal` a scalar receiver that reads the source's text in place (no allocation), calls the same `parse`, and refuses with one `refusal()` now shared with `from_value`; `NativeMappedReceiver` lands it in the `u64`. It follows `HostRequestCompletionId` in the same file.

## The author's test is unfinished

`message/🧪️tests/💌️message/🦀️.rs` (live equals g1-m16), `backbone_origin_decimal_contract_matches_serde_value_and_native_receiving`:

- reads `validDecimals` and `invalidDecimals`, which the fixture does not have;
- builds sources without `disposition`, which the struct requires;
- calls `<BackboneEffectOrigin as NativeScalarValue<DslValue>>::read`, which nothing implements, so the kernel's test target would not compile.

The stage adds the two fixture keys, adds `disposition` to the sources, and replaces the three whole-struct reads by a check that the field port and `from_value` give the same answer, refusal included.

Reading A (taken): each decimal field has its own receiving port, as the derive asks. Reading B: the author means the whole struct to be one scalar (`NativeScalarValue` by hand in place of the derive) and `disposition` to become optional. Their kernel file has not changed, so B cannot be shown.

## Who has which message file

| | sum | refusal of a scoped origin |
|---|---|---|
| live (g1-m18) | 17187a72 | `return-content.message-scoped-origin` |
| g1-m16 | 5ce24209 | `return-content.message-effect` (pattern `origin: None`) |

Both handle `origin` and do the same; they are two spellings of the same lines, so one has to be chosen. The author's has precedence by your word; nothing here depends on it.

## Checked

- g1-m16 read before hand-over (19:43): kernel, return JSON, message test and fixture equal live; message file still 5ce24209.
- **Measured:** a Python restatement of `parse` agrees with the fixture's 5 valid and 9 invalid rows.
- **Inferred:** that it compiles. The whole struct's native receiving is covered by the compile only, not by a test that runs (that needs the value crates' test driver as a new dev-dependency).

## Compile

`semio-framework-kernel` (library and tests; `backbone_origin`). The same g1-m17 log also fails `semio-os-history-record-decode` with 3 errors of its own; this stage does not touch it.
