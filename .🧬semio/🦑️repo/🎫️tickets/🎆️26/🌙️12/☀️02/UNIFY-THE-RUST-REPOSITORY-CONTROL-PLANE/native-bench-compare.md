# Native Benchmark Comparison

## Public route

`repo bench compare` now reaches its native Rust handler through the authored operations catalogue. The handler accepts an explicit pair of reports, an explicit history folder or bare compare against the checkout’s mounted diagnostics history. History selection walks the directory once and retains the two newest distinct timestamps for the current host class. It uses the shared native machine-state path and host CPU sampler.

The comparison domain reads the published report schema and objective table. It validates reports through the first-party JSON Schema validator and retains only report identity, verdict rows and series saturation. It applies the reported direction and authored tolerance, including saturated timing, different host classes, missing values, absent probes and budget failures. English and German terminal text, JSON property order and Markdown match the TypeScript implementation for the public fixture. Benchmark list and compare share the same native numeric formatter. The Markdown file is published before returning a blocking regression or budget failure, and both status classes retain exit 1.

The native route emits structured progress on stderr while leaving the comparison on stdout. It checks interruption while listing history, reading each report and validating a large report. It also honors the caller’s deadline and records the settlement. The process probe sent SIGINT after observing comparison progress on a large report. It returned 130 with empty stdout and no Markdown artifact. A pre-expired caller deadline returned 143.

## Verification

The public macOS test launched the compiled Rust executable with an empty tool PATH. It compared seven cases against the existing TypeScript runner, byte for byte for stdout and Markdown, and checked both history forms, five failures, bilingual list output and cancellation. Ajv validated the JSON outputs. The independent Python comparison and history oracle passed 133 checks in two TypeScript tests. The Rust domain test checked all 18 existing comparison vectors and the same history fixture. The full public CLI cross-checked for `x86_64-pc-windows-gnu`. The process fixture ran on macOS.

The same public probe passed on the frozen optimized executable with SHA-256 `d894ff15b7f6e034eb62d51f9f4c3a23b27d452840320497c0687300eacac30d`. The first launch took 380 ms and the next six took 16.8–20.7 ms, with a median of 18.7 ms. The cancellation sample took 3.5 ms from launch through exit after the progress marker triggered SIGINT.

The first default-history test supplied a test machine directory that exceeded the declared route limit, which caused five test files to be written in the checkout cache. Their creation times and contents were verified before removing them. The final probe selected a private ticket workspace and explicitly checked that its default history resolved inside it. [Public process probe](verify-native-bench-compare.ts)
