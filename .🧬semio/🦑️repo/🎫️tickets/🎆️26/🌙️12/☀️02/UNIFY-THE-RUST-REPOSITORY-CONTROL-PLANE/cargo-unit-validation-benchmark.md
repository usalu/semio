# Warm Cargo unit entry validation benchmark

`benchmark-unit-entry-schema.ts` sampled the actual `.cache/b/r/m/u/e` registry read-only. All 791 parsed samples were accepted by both the live `compileJsonSchemaSubset({$ref:"#/definitions/Entry"}, schema)` validator and independently compiled Ajv. The smallest and largest accepted entries had unchanged SHA-256 before and after the benchmark. Schema SHA-256 was `c4af6204025389c77cd3ec14f14e7421c1191bac3ed9fc37268ad9aaa59acb4a`. This is a concurrent, bounded sample rather than a locked population snapshot.

Values are microseconds per operation: median / p95 of 30 measured batches of 100 calls after five warmup batches, on this macOS host. Physical file reads were issued for each `read + parse` operation but were warm in the OS cache; validation-only rows reuse the same parsed object. Both validators were compiled once before measurement.

| Sample | Read + parse | Read + parse + native validator | Read + parse + Ajv | Native validation only | Ajv validation only |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1,175 B, 1 dependency, 2 outputs | 25.10 / 42.12 | 34.97 / 55.96 | 26.83 / 50.23 | 6.06 / 14.35 | 0.73 / 1.76 |
| 68,745 B, 219 dependencies, 4 outputs | 197.94 / 1,072.45 | 404.30 / 928.16 | 261.92 / 652.51 | 200.78 / 288.52 | 73.82 / 669.85 |

The schema validator costs more than Ajv on these samples; the large-entry median validation cost is approximately 0.20 ms. Batch-level p95s are noisy and independently sampled, so subtraction of p95 columns is not a valid tail-overhead estimate. These numbers omit dependency digest, CAS, holder, restore, process launch and cold disk costs; they are not end-to-end build timings. Ajv remains a test oracle rather than a proposed runtime dependency.

Run from the checkout with `T` naming this ticket:

```sh
"$T/🗑️generated/recovery-seed/repo" tools exec --light bun -- "$T/benchmark-unit-entry-schema.ts" .cache/b/r/m/u/e
```

The harness selects the smallest and largest independently accepted entries in its bounded sample, fails on entry-byte change, and prints exact paths, digests and distributions. It creates no cache entries and changes no product files.
