# Native TeX Unit Planning and Execution

The public `repo units plan --for=tex` and `repo units run --for=tex` now share the Rust unit inventory and planner. The planner reads the Tectonic version from the existing registered Print pin. It does not need a compiler process. The execution path still uses the approved physical Tectonic executable, registry admission, original cancellation boundary and existing receipt store. The retained Print tool setup remains responsible for provisioning the compiler.

The shared scheduler captures each selected document and its reachable inputs under the physical workspace handle. It follows `--only` dependencies, runs bounded independent batches and stages the normalized auxiliary file from each producer for its consumer. TeX reference interfaces are direct. A body edit that preserves the producer’s auxiliary digest therefore keeps the consumer’s cached unit, while a changed label rekeys it. Rust and TypeScript both verify a cached artifact against the recorded interface digest before using it. Existing receipt and result shapes are unchanged.

The tracked LaTeX binding control exposed a planner omission in both implementations. The selected `underscore-control.tex` loads `audit-underscore.sty`, which loads `_.tex`. Both planners now traverse admitted local packages and classes recursively, including literal package/class loading from class and style files. The traversal terminates for repeated references. The Print pipeline still owns distribution-level macro alias staging for products that require it.

## Verification

- Eight Rust package tests passed, including cold/warm reuse, body and label changes, auxiliary repair, transitive class/package inputs and cancellation. The separate Bun tests passed 13 assertions.
- Public tracked TeX planning produced byte-identical JSON from native and owned routing of `3786d6f02d88c4cd3a3a3991fc1055ca7ac99e8d3b9f7823819c0dfac650868c`. Rust took 0.100 s and the owned coordinator took 4.723 s. Both contained the local style and the latter’s real `_.tex` input. The plan SHA-256 was `74560555929d326e0b8c889e4e3e5ded1d0131b850a6cdd92f433e083f92dacf`.
- The final public `repo units plan --for=tex --json` traversed the entire checkout with the native coordinator. It returned 292 documents and 0 external-document edges in 16.317 s. The fixture supplies the dependency-bearing graph because this checkout plan had no such edges. The JSON SHA-256 was `a39c6b1aa5191b3c0eab4a9dc840b4f35119e4c65ac9713836eeb24fe6cd6a67`.
- Public native interruption during the real registered-tool dispatch returned 130 in 135 ms with no stdout or receipt.
- The retained Windows MSVC compiler graph and live source boundary audit included all nine generated CLI files. The CLI observed 192 files, 3,000,831 bytes and 18,440 active lines. The unit executor observed 18 files, 129,406 bytes and 2,115 active lines. The planner observed 28 files, 257,401 bytes and 3,379 active lines. All three are within their existing policy limits. The audit reused the retained unit graph and is a source-boundary check.

## Public Tectonic Results

The normal 2,048 MiB grant admitted the same locked Tectonic provider for the paired CLI proof. Rust and retained execution results and persisted receipt objects matched after excluding only per-invocation timings. Python independently compared seven fixture receipt/latest documents and two checked-in document receipt/latest documents. Both executors replayed the other’s store. The repair case rejected a changed auxiliary artifact with the original interface digest and rebuilt just that producer.

| Case | Rust elapsed | Retained elapsed | Results |
|---|---:|---:|---|
| First two-document cold cache | 75.591 s | 12.503 s | Two real compiles in each run |
| Two-document warm cache | 0.420 s | 5.288 s | Two hits |
| Producer body edit | 2.766 s | 8.204 s | One compile, one hit, one cutoff |
| Repeat body edit | 0.426 s | 6.728 s | Two hits |
| Producer label edit | 4.728 s | 7.462 s | Two compiles, one cutoff |
| Repeat label edit | 0.366 s | 6.306 s | Two hits |
| Checked-in document cold cache | 5.411 s | 9.982 s | One real compile |
| Checked-in document warm cache | 0.391 s | 6.375 s | One hit |

The first cold Rust invocation encountered a long first registered-compiler process. The comparison ran afterward using the same installed provider and tree. The first cold timings measure the observed invocations under those differing conditions. The checked-in document was `underscore-control.tex` with `audit-underscore.sty` and `_.tex` unchanged throughout the proof. Its paired output and interface hashes were `0b4d938af917775becf8d2dca1b99c61fbd3f04591f9775a6ff5a0c76cd37d0a` and `a63ed92cf938e64029f9aa4608052c8b5566b9c9fd99d3542a6b2cdc4bcba023`.

The final build `baa45dbbd1be647e94cf1dc51194adfaecec4f431da7cd00ab4dbee5a95d2802` replayed both fixture receipts in 333.5 ms, with German progress and summary and no compiler dispatch. The final German plan returned two tracked document rows and wrote their full inputs. The earlier admitted test executables and their exact digests are recorded in the cleanup ledger. `verify-native-tex-run.ts` and `verify-tex-run-cancellation.py` are the repeatable public checks. `🗑️generated/tex-dag-public2.log` contains the complete proof while the ticket is open.
