# Authored-decimal margin for the four cubic-linear cube patches

This ticket-only research increment bounds the difference between the exact STEP decimal control points and their admitted binary64 values, and composes that error with ifc-cubic-subdivision.ts. It does not authorize a renderer or a solid. analyzeCubicSource owns one immutable source string: it privately runs the canonical IFC4.3 parse and the existing cubic-linear surface admission, then independently scans the same capped source with the canonical STEP reader. It joins each of the 32 referenced Cartesian-point IDs to that private graph, requires simple three-real point records, and verifies each rescanned value’s exact binary64 bits against the graph. Original numeric token strings remain inside the scan and are never returned. This is intentionally a **two-pass research witness**, not the production same-parse carrier or an event/history/worker handoff.

The reported SHA-256 is of UTF-8 encoding of the supplied JavaScript source string, computed by the same research call. The original source’s reported hash matches the official fixture’s bytes; an arbitrary caller-supplied string or digest is not a trusted file handle or renderer capability. The function validates the four IDs and admissible surface/control schema, but is not a general IFC schema, trim, unit or source-custody admission. It returns numerical observations and cells; any future authority must bind immutable cells, their bounds, original bytes and the actual document revision itself.

## Exact arithmetic and composition

For each bounded STEP real token, ifc-decimal-binary-margin.ts represents its signed decimal as a/b and the actual IEEE-754 value as p/q using exact integers. Its absolute error is |a q − p b|/(b q). Integer bit lengths and exact comparisons choose the least representable power of two greater than or equal to that ratio, with exact zero and signed-zero binding handled separately. It requires the caller’s supplied binary64 value to be exactly the token’s parsed value, accepts only the reader’s decimal-point real syntax, limits token length to 64 and explicit exponent magnitude to 100, and refuses nonfinite or unrelated values. The pure helper supplies mathematics only, not ownership authority.

For each 3D control point, let M be the greatest axis error bound; 4M is an exactly representable conservative upper bound for the L1 distance across its three axes (unless overflow, which is refused). The maximum over the eight control points bounds the source-decimal patch versus the binary64-control patch everywhere, because cubic and linear Bernstein weights on the normalized unit square are nonnegative and sum to one. The existing per-cell certified error already includes binary corner rounding and bounds the binary64-control patch versus its emitted triangles. The triangle inequality composes the two.

To avoid wasting half the error budget, remainingSurfaceBudget takes the predecessor of the rounded subtraction tolerance − decimal margin; that is strictly no greater than the exact positive difference. The numerical subdivider must stay within that captured budget. combineSurfaceBounds verifies the supplied numeric bound is within it, rounds the sum outward, and refuses anything exceeding the requested tolerance. The representable tolerance itself is safe when a rounded addition equals it, because the downward reservation establishes that the exact sum lies strictly below it. The helpers reject invalid, negative, nonfinite or exhausted budgets. This is a conservative parameter-matched bound in the input coordinate system; it says nothing about a rounded knot-parameter conversion, units or world transforms.

## Original fixture and independent evidence

Official cube-advanced-brep.ifc SHA-256 c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161. The four source-owned #122/#138/#154/#170 patches each admit eight distinct Cartesian points (32 total). At requested 0.01 input metres, each yields 64 complete parameter-square cells; each patch’s conservative decimal margin is 2.220446049250313e-16 m, and the largest composed cell bound is 0.005336036733533289 m. The per-point 4M bound is conservative and need not equal the true conversion error.

Independent Decimal.js at 200 digits reads the original STEP point decimal text itself, recomputes 64 point L1 errors across original and modified files, and evaluates 1,536 parameter/triangle comparisons against the composed bound without an epsilon (20261230T045815336Z-60190-g1srrt). The modified #125 control text changes 0.333333333333333 to 0.33333333333333298: both parse to the same full binary64 graph, but their exact decimals and source SHA-256 differ (changed source ea48611ac15824e1834af2d73d85b982abab315ea9f8717e16210fc6a3126e6e). Both independent source evaluations satisfy their own conservative bound. Identical reported maxima for this edit are expected because other coordinates still determine the per-patch maximum; equal maxima do not establish equal provenance.

Neutral schema-first vectors plus 512 deterministic signed/exponent cases were checked against 500-digit Decimal.js and exact bit-decoded binary64, including minimal power-of-two and invalid-syntax refusal. A separate 1,200-digit Decimal.js test checks directed budget subtraction/addition over exponents −1000 to +900. Source tests cover comments, separately sourced same-rounded values, captured options, cancellation in parse and during scanning and subdivision, source/work/tolerance limits, and exact 256-versus-255 global cell boundaries. Final run 17 tests / 1,389 assertions, 20261230T045815347Z-60188-dokcnu; strict TypeScript 0 diagnostics, 20261230T045815336Z-60189-165rog. Sampling supports the implementation, but the stated all-parameter bound rests on the exact rational/convexity argument and should receive independent numerical review.

## Bounds and outstanding authority

Source cap is 250,000 UTF-16 code units; the canonical parser is capped at 4,096 entities, 100,000 values, depth 64 and 64 code units per numeric token. The scan limits work to 4,096 records and 32 distinct admitted points; source exponent magnitude is at most 100. Subdivision retains the existing maximum depth 12 and a global maximum of 4,096 cells across all four patches. Progress/cancellation checkpoints use the existing control while parsing, scanning and every 64 subdivision turns. Options are captured before the first asynchronous suspension. The independent string encoding/hash, two source passes and temporary graph mean this is not a measured or production-optimized source owner.

The official cube remains unsupported as a solid: four declared lower edge curves are 2D and no authorized general 2D-to-3D lift or complete oriented trim proof is established. This result certifies the complete normalized square for research only. It does not establish exact source-byte identity across arbitrary decoding, source-to-worker revision authority, shared-edge subdivision, conforming topology, per-document grants, Jacobian/normal validity, affine/unit conversion or floating transform errors. No ordinary or registered file was edited and no cube preview was published.

## Ticket inputs and SHA-256

| File | SHA-256 |
| --- | --- |
| ifc-decimal-binary-margin.ts | 3f50bd343fda42db966435b6fdaa6815163a6a33b449e871c71826de015175bb |
| ifc-decimal-binary-margin.test.ts | affac1635c4499d2d16e629211490a56a362bb6eaf33bf4aad902bc7ca6d5c7e |
| ifc-decimal-binary-margin-cases.json | 05707d72604924c12f37045bab4f75acc07e4f3d388247297080ec3fbe540750 |
| ifc-decimal-binary-margin.schema.json | 399edfd212324c4f5abdf37f40053b27d8a337c25cac1b69e77e4585964abc31 |
| ifc-cubic-margin-compose.ts | 79aa6259c122f8ce16f1b7de964d677b3a0ad4d754d1c4586434a21d13aca72f |
| ifc-cubic-margin-compose.test.ts | ab19f684824c7024a1a6be74bfe3f5f9dd09da507acd542d2476bd710854b089 |
| ifc-cubic-source-bound.ts | 9ed7be88530536571e099491fe32488e5c70ef61e8aaf747c8221b585c816a91 |
| ifc-cubic-source-bound.test.ts | d636b5da3050c3a45cc650cf00c514beb410ea05ecd690e44f4723938e0bf239 |
| ifc-cubic-source-decimal-oracle.ts | 805cd1fa71ace4f31af913bf01f63868ad3df57919b276fc740d72e4e62b387a |

The separately frozen numerical subdivision source and proofs are catalogued in ifc-cubic-subdivision-certificate.md.
