# Grid Fill Tick Laws

Grid2D and Grid3D native fill laws now record visible solver trace changes independently of published outcomes while driving each run with one unit of fuel. Each actual preview must contain a decodable payload; every recorded visible-turn trace must appear in a delivered payload in FIFO order before completion. The example must produce at least two qualifying turns and two positive partial payloads with a strictly increasing decided count. Terminal assignments still match the native solver oracle. The trace accessor is compiled only for tests.

Preparation and publication retirement may yield without output. Several lower-level solver pulses may be grouped into a single qualifying visible turn. The test therefore tracks visible turns, rather than demanding a preview from every cooperative call or individual solver pulse. An initial preview and a terminal preview can have no new visible trace.

Changed the Grid2D and Grid3D fill Rust modules and their respective native unit-test files under each artifact’s editor edit-mode fill tool. No production behavior was changed.

Validation: source paths and asynchronous publication flow inspected; no new native build was started because the existing admitted/queued native sessions own the available capacity. These assertions are not yet confirmed by a completed native test run. Existing language-agnostic tick fixtures and oracle comparisons remain in the test suites.

Attempted syntax-only rustfmt checks through the repo tool; all waited on the capacity ledger and were cancelled before execution.
