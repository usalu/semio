# Release Source Verification Throughput

The last macOS ARM64 production release finished in 595.155 seconds. Its 173,123-file source cut covered 1,704 MiB. Two detected concurrent edits in source admission triggered new observations, so capture took 117 seconds across three attempts. Cargo product planning and compiler ownership took 311.6 seconds. Initial locked metadata and unit-graph generation accounted for 3.682 and 3.298 seconds. Exact compiler reuse restored 338 outputs, and Cargo built 45 remaining units. The CLI library took 32.544 seconds, with final binary compilation and link taking 77.500 seconds.

The production prepublication guards took about 40.7 seconds combined. Both checked the full frozen tree. Post-publication low-disk recovery accounted for about 110 seconds. These windows come from the production profiler and describe different phases of the same invocation. The verification benchmarks below do not estimate the cost of the concurrent edits, the compiler lane, or disk reclamation.

## Bounded native digest pipeline

Strict snapshot enumeration now keeps at most two batches of expected regular files in flight with the previously installed Rust digest worker. The authored worker still limits every batch to 1,024 paths and four readers. The verifier drains responses in submission order, reports progress as it applies each completed comparison, and aborts and joins pending work before surfacing cancellation or a refusal. A serial reader remains the default. The release guard opts into two batches only when the exact independently qualified prior generation is still current.

Both publication checks retain the same anchored digests, missing and additional path checks, strict symlink checks, source row bytes and receipt binding. A failed or cancelled validation cannot publish a replacement. The fallback stays available under the same conditions as before.

## Real admitted verification

An interleaved comparison used one normal 768 MiB admission, the same source `8e2799e7981acb82e9492f0d1bd02e6a934aa5fb85bb37a9214b65eebd2293c8` and the same verified installed Rust worker `176a402fddd03e583e4853232fdc88e8421359e35c1744c94d023edef9340400`. Each pass independently verified all 173,123 files and received 173,004 Rust digests, with the remaining observed inputs checked through the normal fallback. Both modes use the same owned worker transport, traversal, digest comparisons, deadline, and progress cadence.

| Verification | Samples (seconds) | Median (seconds) |
| --- | --- | --- |
| Serial | 21.043, 20.603, 20.898 | 20.898 |
| Two pending batches | 13.628, 14.350, 11.313 | 13.628 |

The median fell 34.8%. Two passes at these medians would save 14.5 seconds. An earlier production-callsite comparison measured 19.011 and 18.802 seconds before the change, then 13.987 and 15.087 seconds after it. No compiler build was started to measure either comparison.

The checkout verification suite passed all six tests and 45 assertions. The neutral corpus and independent Node SHA-256 oracle check bounded lookahead, ordered progress, missing and added paths, changed row bytes, and exact refusal/cancellation behavior. The maintained source-bound release suite passed all five tests and 141 assertions, including real binary-and-receipt publication, qualification of the prior worker, and refusal after physical source drift.

Reproduce against the retained cut with:

```sh
repo --lang=en capacity run --memory=768 --jobs=1 -- repo --lang=en tools exec --light bun -- \
  "$T/verify-native-release-source.ts" "$PWD" "$PWD/.cache/s/8e2799e7981a" \
  serial-rust rust rust serial-rust serial-rust rust
```

## Production confirmation

The next source-bound build used two production verification gates on a new 173,136-file cut. Each performed all checks and reported 173,017 anchored Rust digests. The prepublication workspace body's measured self time decreased from 40.661 seconds to 29.828 seconds. The managed installer accepted and activated the independently qualified binary and its matching receipt. [Native read and release verification cut](native-read-control-plane-release.md)
