# Coherent simulation status observations

The browser acceptance driver reads the visible run ID and its live status within one browser turn. The annual-run check and cancellation scenario use the same read, so a rendered transition between two automation calls cannot pair an earlier run ID with a later run's completion or cancellation. The run scenario records acknowledgment latency when the exact cancelled run reaches its aborted state. Its existing refusal deadline and release outcome IDs are unchanged.

The schema-backed neutral law uses the actual browser callback against JSDOM, commits a new run between automation turns and compares the observed pairs with SQLite. The case retains a full-width u64 identity as text. The focused JSDOM, scenario inventory and release gate suite passed 38 tests and 920 assertions in `20270101T140104808Z-55603-fibu1d`. The current release still needs a real candidate browser run and a measured cancellation result.
