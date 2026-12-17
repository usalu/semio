# Release storage preflight

The regular release preparation validates its published canonical lease backing before generating Rust UI inputs or entering source capture. It reads the directory layout from the native storage owner and reports the exact missing anchor path. A cold namespace can still proceed into normal provisioning. The later opener retains its normal verification and custody.

The earlier private release attempt copied at least 184,320 files before it detected the same published lease conflict in the Cargo-lock settler. The real private release entrypoint now stops at the early check with the missing `.cache/b/l/fixed.dir` and exits 1 before any copy progress or retained digest. No live mount or lease rows changed.

| Evidence | Run |
| --- | --- |
| Red release ordering fixture | `20261217T011412217Z-66266-yi085i` |
| Green release ordering and native partition layout fixtures, three tests and 26 assertions | `20261217T011614532Z-68283-apccwd` |
| Real release preparation refusal before source copy | `20261217T011626949Z-68446-x39kaz` |
| Official source-bound release fixture | `20261217T011634425Z-68543-lkc1ui` |

The exact retained-source compiler check still requires a usable declared lease namespace and Rust compiler backing.
