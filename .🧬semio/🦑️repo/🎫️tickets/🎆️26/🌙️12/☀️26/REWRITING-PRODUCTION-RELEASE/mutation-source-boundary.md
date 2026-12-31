# Rewriting mutation source boundary

The held WASIp2 unit contained 58 authored files against the 32-file limit. Its 18 mutation groups now each own their implementation, diff and inverse in the same Rust module; the mirror continues to expose the same public paths. The original implementation bodies and JSON schemas remain in their corresponding groups, and the two operations-owned groups were not changed.

`repo limits` reports no source boundary near or over for the mutation crate. The catalog-based structural test `mutation-inline.test.ts` validates the language-neutral oracle with Ajv and checked the 18 module mounts, descriptors and preserved diff/inverse scopes (109 assertions passed; run 20261230T163240677Z-58154-5i8pt8). The schema registry includes the aggregate mutations source; it does not include removed diff/inverse leaf paths. Rust behavior and compilation still require Cargo verification.
