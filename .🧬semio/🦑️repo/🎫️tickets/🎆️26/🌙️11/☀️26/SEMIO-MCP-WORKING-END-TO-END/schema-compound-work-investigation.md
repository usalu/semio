# Schema Compound Work Investigation

The original Work state holds one reservation. Its three-unit quote cannot pre-admit three independently authenticated one-unit actions: preparing another reservation while the first is live is rejected. The focused `a_three_unit_reservation_cannot_admit_a_second_action` test proves this, and the existing preflight retry test also passes.

The Source's Work admission callback owns its verdict. Native job admission validates the fresh Source and checks its recorded clock; decoder admission checks pause, cancellation, and fuel. The contract does not issue a transferable compound authorization, so bypassing subsequent callbacks after a preflight would skip Source checks. Partial settlement and construction grant, acceptance, and publication can also remain pending independently of that quote.

A safe fix must retain the metadata construction action, Work action, receipt, partial outcome and proof, plus Post and release construction actions and completion, under the same Source through their respective pending states. The recovery route must run before matcher selection and before close, with the original Work and construction loans. Matcher close currently receives an original retirement close loan and a retained allocation effect, while the metadata path uses `NativeDecodeControl`; its owners must provide a recovery turn before retiring the matcher. The existing `NativeReceivingEffect` recovery and the test-only `ReceiptPayout` are relevant examples, but neither directly implements this payout.

Validation: framework workspace `cargo test -p semio-framework-value-native-schema work_exhaustion_tests --lib` passed two tests. No production recovery fix is included in this investigation.
