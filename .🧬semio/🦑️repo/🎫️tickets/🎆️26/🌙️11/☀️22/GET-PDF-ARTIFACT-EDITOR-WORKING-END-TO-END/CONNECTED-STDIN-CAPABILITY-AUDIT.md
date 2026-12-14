# Connected Native Stdin Capability

The native transpiler accepts a non-flag path and calls `std::fs::read` on it. On this macOS host, an independent small Python `os.open`/`os.read` probe successfully reopened both `/dev/stdin` and `/dev/fd/0` and read the exact four bytes `000102ff`. This establishes host descriptor behavior, not an actual native-transpiler run or cross-platform support.

The repository-owned child input API requires an issued Original control for input. Its finite binary input policy allows at most 4 MiB per binary input, and its framed/interactive channel allows at most 16 MiB total. The verified Space and Stdio components are approximately 162 MB and 247 MB, respectively, and the ticket activation currently supplies no issued control to this materializer. The existing owned interface therefore cannot deliver either component over stdin while preserving its authority and policy. A raw spawn or unbounded policy bypass would not satisfy the requested contract.

No stdin adapter was implemented. No real native transpilation or full activation was run. The previously implemented byte-input route still uses the selected path-based native child and one owned temporary input.
