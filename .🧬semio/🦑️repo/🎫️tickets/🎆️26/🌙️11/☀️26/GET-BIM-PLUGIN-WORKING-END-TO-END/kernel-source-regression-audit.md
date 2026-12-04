# Kernel Source Regression Audit

Generation192 ran nine kernel protocol tests; five failures are in CreateApp source, compiler and task ingress. The three test files and the two renderer source owners match that snapshot byte for byte. Shared job construction differs only by new vacant-field initialization APIs, with no change to the construction settlement path.

The tests use fixed single-turn assumptions for publishing fields or constructing the candidate. The actual original construction admission has binding, receiving and settlement stages and can return pending while preserving custody. The ingress fixture starts an empty decoder even though the fixture caller exposes admitted_decoder and receipted_decoder prerequisites. These are investigation leads, not proof that changing either fixture resolves all failures. The source retirement failure occurs at an unreported cancellation cut and remains independently unexplained.

The live host run owns the existing Cargo target; no duplicate compilation or production modification was started. An isolated run with assertion diagnostics for cursor, failure and retained progress is needed before choosing an admission or retirement fix.

## Ingress prerequisite repair

The receiving owner explicitly runs decoder admission and returns pending before construction whenever its Source loan and work issuer are absent. The ingress fixture now obtains its decoder through the existing paid receipted_decoder helper before exercising the constructor. Because that decoder owns a real Source loan, the test checks the producer loan directly and pays decoder closure before asserting that all Source loans have returned. No production code changed. A focused Cargo run is pending the existing owner run.

The CreateApp cancellation-cut failure still requires runtime evidence: its closure first waits for external loans, then the original actor closes its own decoder and birth driver before Source retirement. No sound conclusion about which frontier stalled follows from the existing bare assertion.

The assertion failure does not identify which cut failed. The separately passing pending-admission test also closes a source with no received fields, so the existing log does not establish a cut-zero failure.
