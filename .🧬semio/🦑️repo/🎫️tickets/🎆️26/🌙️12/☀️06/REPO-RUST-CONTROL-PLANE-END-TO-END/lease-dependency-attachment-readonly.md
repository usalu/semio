# Lease and dependency directory attachment

The current native and TypeScript read-only predicates both accept the workspace lease directory `.cache/b/l` and dependency directory `.cache/b/d`. In both, `fixed.dir` and `image.json` are regular files on the same backing as distinct `m` and `v` directories. The receipt matches the anchor’s physical identity and envelope. Both anchors explicitly declare `caseFold: "insensitive"`. The machine-control lease fence at `.cache/b/c` reports open.

| Partition | Filesystem bytes | Published physical bytes | Authored capacity bytes |
| --- | ---: | ---: | ---: |
| Leases | 66,060,288 | 67,108,864 | 67,108,864 |
| Dependencies | 29,176,627,200 | 29,177,675,776 | 34,359,738,368 |

The first TypeScript observation `20261217T030219360Z-69909-06wd4x` accepted both receipts and observed missing workspace package links. The later observation `20261217T031121972Z-76275-b83hd4` accepted both receipts again and found `@semio-tech/process` resolved to the workspace package. TypeScript and Ajv resolved into dependency generation `0b4372cf46a543e4a28b`.

## Native correction

The original native observation `20261217T030418172Z-71301-79h1zu` reported `Ok(())` for the fence and `Err(Unsupported)` for both receipts. In `store/📁️directory/📋️observation/🦀️.rs`, the generic `DirectoryAttachment` observer recognized the permitted case-fold flag only on Windows. The process directory anchor schema expresses `caseFold` as an optional constant, independent of platform. The process publisher writes the flag when its approved case probe produces a fold-safe refusal. A case-sensitive partition uses the canonical anchor with the field absent.

Native observation now accepts either canonical representation. The same-volume and same-identity checks, bounded canonical-byte verification, filesystem envelope, placeholder, cancellation and pending-transaction checks remain in the observer. The compiler still owns its case-sensitive placement requirement. The observer reads the published mode and performs no writable case probe.

## Evidence

- `20261217T030933917Z-74853-0sjzxz` linked current Rust source to the exact q7 dependency metadata and archives. The portable attachment corpus reproduced the false `unsupported` result for the valid case-fold anchor.
- `20261217T031004725Z-75275-n3o7bn` ran the same corpus successfully after the correction, then compiled and ran the live read-only probe against current Rust. It reported `namespace_fence=Ok(())`, `leases_attachment=Ok(())`, and `dependencies_attachment=Ok(())`.
- `20261217T031121972Z-76275-b83hd4` ran the independent Ajv and filesystem oracle. An anchor with the optional flag absent and an anchor with canonical `insensitive` each read current. The unrecognized flag and mismatching receipt device each read invalid. A post-observation change to the original anchor read changed. The same run passed scoped diff whitespace checks and the TypeScript live read.

Live probes read current production directory receipt and fence predicates without acquiring a lease, opening a mutable queue, or recovering or publishing a partition. The private test uses local filesystem identity and the native receipt comparator. These runs used Darwin and left physical storage untouched. The retained installed doctor and the native release generation were outside the proof.

