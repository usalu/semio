# Native MCP remote cache result validation

The native MCP remote cache status tool had eight ways to return success with an unusable report. Its subprocess exit code was the only success test. Those cases reproduced over stdio in Repo run `20261217T071805268Z-95971-018fxd`.

The typed path now decodes compact JSON against the published remote cache Status schema. The subprocess exit code remains available independently of `resultCode`. The tool advertises distinct result codes for missing capture, invalid output, oversized output and an unavailable validator. Duplicate JSON members fail validation. A valid offline status still returns its diagnosis as data. A nonzero child exit retains its original failure path.

The full source-linked wire proof passed all twelve neutral fixtures in `20261217T072002518Z-97541-y5mb0j` within a 384 MB reservation. Ajv independently verified the domain report and exported tool schema. The fixture corpus covers both capture limits, compact-size accounting with whitespace padding, an actual child exit of 7 and a valid offline report. The adjacent published inputs and event digests passed in `20261217T072002567Z-97542-dtzoqr`. The scoped diff passed in `20261217T072014278Z-97675-opxsep`.

The proof uses a fixture child on macOS and the current Rust source. It covers the MCP remote cache status tool. Live cache availability, graph result validation, a fresh full Repo linker run and activation remain separate verification steps.
