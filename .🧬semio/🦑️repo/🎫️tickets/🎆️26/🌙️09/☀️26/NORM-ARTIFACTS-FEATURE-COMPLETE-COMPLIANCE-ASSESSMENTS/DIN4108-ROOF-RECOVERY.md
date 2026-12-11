# DIN 4108 Roof Drying Reserve Recovery

The catalogue was overwritten by a replica conflict. The recorded winner SHA-256 was `086f19a3bbfe10a68a78b7918a6add60a36b5c7647c681ad5be2c9112e3d67e6`; immediately before recovery the current catalogue matched it exactly. Lost bytes SHA-256 `8e1f721e1919351be2ff111f1ae4f7c806e8c5e6f54e613f53ef05708caf3291` were retrieved with `repo replica conflicts --show` and restored. A line comparison showed only additions for DINA-10, without removal or replacement of current content.

The existing language-neutral fixture contains ten cases for documented temperature and airtightness routes, missing evidence, and the strict dew-point boundary. The primary NABau interpretation dated 29 October 2024 states that either the coldest point reachable by airflow remains above the indoor dew point, or a permanently airtight plane on the room side of the timber construction excludes airflow with case-specific justification. Other moisture checks remain applicable. Source: https://www.din.de/resource/blob/73714/17ac9f70b02840c546fcc97662e50baa/auslegungen-zu-din-4108-3-data.pdf#page=1.

Validation: targeted `repo test-rust` was started but produced no result after more than two minutes and was cancelled; no new passing test is claimed.

## Verification after recovery

The extracted production drying-reserve decision agreed with SQLite and the neutral fixture on all ten cases using repository-managed Rust. D-39 now links DINA-10 directly in the moisture section. The 15-standard catalogue verifier passed after regeneration of the DIN 4108 Rust twin.
