# Doctor published storage backing

The native Rust storage probe reads the authored directory layout. A physical partition directory with its published receipt present and the declared anchor absent now reports `published-backing-missing`. A cold directory remains `absent`. A pending publication still follows the separate age-based diagnostic. The English and German report names the affected partition with an error when the backing is absent and no publication is pending.

The catalogue and fixtures now agree with current directory-based storage. The report oracle dropped four superseded image-era rows, added current directory publication, directory dead-publication and replica-rate rows, and refreshed the exFAT case's already-authored bilingual fix rendering. The legacy dead-publication aggregate was corrected to match the fixture's single warning. Unchanged report rows retained their authored bytes.

| Evidence | Run |
| --- | --- |
| Rust red, the published missing case was reported as absent | `20261217T012425103Z-75091-dvdy6s` |
| Independent physical layout oracle, 12 valid rows and four schema refusals | `20261217T012341957Z-74651-kpvr1x` |
| Rust green, 11 passing tests including report/rendering parity and the physical layouts | `20261217T013328489Z-86340-yvvu8i` |

The Rust test runner compiled the live doctor core and live probe with selected retained dependency archives and the pinned macOS arm64 toolchain. This did not build or install a full Repo release. The active lease mount was untouched.
