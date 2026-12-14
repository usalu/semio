# Standalone IFC2X3 verification and BIM checkpoint

## Executed Rust and independent IFC validation

The exact staged core of `zay-common-graph` compiled and passed 17 Rust tests. They cover mandatory header shape, ordered IDs, missing references, exact checkpoint counts, overflow/refusal, binary and decimal validation, Ready-only cursor issuance, original-source recovery and canonical byte emission. The standalone harness verifies the candidate inventory and every extracted source postimage. It supplies standard-library imports, remaps crate paths and excludes framework-specific derive attributes and peripheral writer tests. It exercises the real providers' lexical logic and Part21 writer bodies. It does not compile their workspace registrations, original-job effect integration or the BIM app.

- `zax-axis-header` passed 15 isolated tests including emission in `20261212T082616663Z-62520-82i9tn`.
- IfcOpenShell 0.8.4.post1 accepted those actual emitted bytes as IFC2X3 and resolved row 1 to an IfcSIUnit with LENGTHUNIT and METRE in `20261212T082640723Z-63018-i0iwu2`. The output is 206 CRLF bytes.
- The newer `zay-common-graph` compiled in `20261212T082640741Z-63019-kysw1q` under a 768 MiB grant and passed all 17 tests in `20261212T082704635Z-63539-08n9wc` under a 256 MiB grant. Its emitted file is byte-identical to the independently decoded file at SHA-256 `948b38eaaf94bef976bc8c2734e6367b3da3326110bafdb0857fc9a7c6aaa343` under `20261212T082713911Z-63801-cswh73`.
- The first harness attempts uncovered missing local import and crate-path remapping in the harness, both corrected before these runs. The latest compiler emitted a pre-existing unnecessary-parentheses warning and a new unused pair of imports. The next provider stage can remove the pair.

Reproduction inputs are [the exact-core harness](verify-ifc2x3-frontier-standalone.ts) and [the emission test](ifc2x3-frontier-emission.rs.in). The preceding values-only harness also compiled and passed five tests. Those tests are included in the larger check.

## Candidate and other live work

`zay-common-graph` contains 91 exact paths at `102c71bcdfad721293f2d970a08a62458df5a89be5ad5cf63cb5776e159d15f4`. Composition was `20261212T082616657Z-62521-zxx3jm` and the guarded live-preimage and capacity-interface check was `20261212T082622819Z-62709-kjperd`. The local replica remains fenced, the original source cuts remain leased, and no shared product files were promoted.

- Cold IFC4 now has staged initial origin and axis rows bound to the exact original SnapshotRead and job-source loan. The warm writer shares the row layout and normal deduplication. The application cannot consume this partial graph and five bootstrap rows plus transfer remain. The writer syntax passed in `20261212T082428472Z-60045-7tw4t1`; its authored Rust regression remains unrun. See [the origin receipt](ifc-original-ifc4-origin-zaq.md) and [the axis receipt](ifc-original-ifc4-axis-zav.md).
- The staged mounted House pair regression keeps actual host-queued IFC4 bytes and checks that the BCF selections resolve to IFCSTAIR and IFCWALL in those bytes. It is not yet compiled. BCF still uses its synchronous output path. Two isolated ZIP studies passed independent library format checks. The deflated metadata preflight preserves the existing archive method and still needs canonical compression work and mounted custody. See [the mounted regression](bcf-mounted-pair-zat.md) and [the ZIP metadata receipt](zip-deflated-preflight-zaw.md).
- The IFC2X3 common header and graph traversal are in the full candidate. Provider policy only narrows their generic checks. The provider wrapper still owns the necessary ordering and cursor issuance. The next integration needs a single sealed inline check and actual mounted caller custody, including fallback and cancellation. See [the latest graph stage](ifc2x3-common-graph.md).

The host sporadically admitted light tasks. The 08:24 UTC capacity sample still had warning pressure, 13,734 MiB swap, negative effective headroom and 14.66 GB free disk. No full BIM build was launched. Fleet readiness remained zero on the latest worker sample. Full browser, exact same-cut published IFC–BCF, registered Stdio and native WGPU House acceptance remain outstanding, as does a completely source-funded cold House export.
