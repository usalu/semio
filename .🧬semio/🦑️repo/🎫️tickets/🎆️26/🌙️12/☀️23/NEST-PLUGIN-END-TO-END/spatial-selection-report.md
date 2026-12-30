# Spatial selection and staging pages

The scene reuses an index of placed copy identities and an index of staged identities, retaining document-order staging and sorted selected extras. Editor selection uses exact string membership. The page source is limited to the spatial engine authored-instance prefix, with one empty page when none wait, stale pages clamped, and selected waiting copies retained beyond the page.

The shared JSON fixture covers selection order, duplicate identities, partial final pages, and clamping after placement. Additional Rust tests cover the 20,000-instance prefix. The independent Python reference compared linear and indexed selection on 20,000 identities, returning identical ordered results (1.753 s versus 0.005 s on this run; illustrative algorithm measurements only). A lightweight rustc harness compiled the actual paging helpers and passed paging and prefix checks. Full native crate tests were not run.
