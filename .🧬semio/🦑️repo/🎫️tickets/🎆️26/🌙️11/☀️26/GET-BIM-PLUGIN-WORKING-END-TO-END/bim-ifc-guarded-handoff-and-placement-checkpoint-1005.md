# IFC release handoff and placement checkpoint

## Verified candidate inputs

- The [105-path corrected IFC review](🗑️generated/bim-release-review-r09-ifc-3619def5677240d18287.json) has SHA-256 `3619def5677240d18287cc9823e6a40354120ac655afbae3f1e52a5e91ec7f72`. Run `20270101T100516297Z-70188-fb9vi7` verified its staged object hashes and matched new IFC preimages against provisional 1739. The approved r09 review still has SHA-256 `66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a`.
- The [checked world-placement stage](bim-ifc-world-placement-checked-stage-1001.md) uses constant-space traversal, detects malformed and cyclic ancestry, and skips corrected occurrences whose native world frame cannot be established. The [column fixture](ifc-column-placement.ifc) exercises a 40-link chain and has SHA-256 `4e1065b4bb801f4c70cb87810523b8bc684213a9c12c2e05cab8ac4cf9782c89`. IfcOpenShell run `20270101T095940447Z-63494-kto9no` verified six column solids, 70 Section solids, a mapped origin probe and two slab solids. The staged Rust sources also passed parsing and independent three.js transform vectors.
- The [promotion evidence verifier](bim-ifc-scope-evidence.ts) now requires release-bound browser results for column placement, slab placement and Section pagination. Both supported languages must report 70 Section targets. Missing, mismatched and altered evidence fail closed in the focused acceptance tests.
- Run `20270101T100448119Z-69707-qr68tk` passed 245 tests with 3,475 assertions across 67 files. These cover source staging, models, Worker behavior in isolated fixtures and release tooling. They do not substitute for the native build or mounted browser runs.

## Disabled pane lifecycle review

The [267-path review](🗑️generated/bim-pane-disabled-boundary-source-issued-patch-and-range-successor/review.json) has SHA-256 `b32317928e464e5c5c4ed0c242236f2b79d3781c20927ce9faa6e6c60708a83e`. Run `20270101T100516297Z-70188-fb9vi7` verified every preimage against provisional 1739 and every staged output hash. [Issued patch accounting](bim-pane-exact-issued-patch.md) checks exact committed receipts. [Byte-range custody](bim-pane-range-custody.md) holds a close until an action-owned read completes or observes cancellation in its queued turn. The gates remain disabled. Full earlier-publication census, authenticated native terminal, connected native build and browser evidence remain open.

## Build and Pages

The [successor watcher](bim-ifc-successor-watch.ts) is running as `20270101T100248851Z-67517-4ahv1u`. It waits for the exact approved r09 command to exit successfully before validating its parents and starting the pinned [corrected IFC handoff](bim-ifc-successor-handoff.ts). The handoff launcher SHA-256 is `6e77f396b2e8bece42a99d84d5a5d40acfc704fc7f222cc146fda951da7afe98`.

The r09 build `20270101T045909792Z-88579-e77rvy` is live at Cargo workspace 11 of 254, waiting on host capacity for the WFC bridge. JCO `20270101T082219210Z-97944-yslj7k` and the isolated native geometry check `20270101T092317487Z-20990-ghna7v` are also live and waiting on admission. The corrected candidate build, its native and mounted browser acceptance, and Pages installation remain pending.

The [GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) is clean. Its verified baseline `release.json` still has SHA-256 `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. No new output was installed.
