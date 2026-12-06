# Cargo cache miss diagnostics

The unit lookup journal now records a bounded set of reasons when compilation follows rejected cache entries. The unit cache’s churn report counts how many missed compilations encountered each reason. Several variants may fail for different reasons before one compilation. The evidence contains categories only, with no paths, environment values or cache payloads added to the journal. Hits retain their normal output.

A malformed newest record previously hid usable older variants. The reader now checks the authored Entry schema before touching the record, continues its bounded scan, and validates final restored output names. The regression restored bytes from the older physical entry. A six-case neutral fixture exercises entry absence, malformed records, incomplete outputs, changed dependencies, changed environment, and absent objects.

The storage contract and targeted churn tests passed 24 cases with 375 assertions, including independent Python inspection and Ajv validation. Six real Cargo builds across members, lanes and terminals passed 32 assertions in 6.81 seconds. That original test created a second checkout but inadvertently ran every build in the first. Each crate compiled once, and the first-time misses carried the reason in the churn report.

An independent sample found 791 existing entries valid under both validators. For a small entry, warm read, parse and schema check cost 35 µs median. The largest sampled entry, with 219 dependencies, took 404 µs. This is measured validation cost. A release build wall-time saving has not yet been established. [Benchmark](cargo-unit-validation-benchmark.md)
