# XLSX inference owner recovery

The live cell-address owner declared three absent authored children. Its SHA-256 `671a4424e69614e7da0f71a8da6c21ad984949f287e420d2db088e74bba4855f` matched both g1-m11 and g1-m16. The exact g1-m11 files were recovered after confirming g1-m16 lacked them, without overwriting live source. g1-m08 had a divergent caller and cell-style file and was not used. Survey receipt: `20261227T054251173Z-91867-uzcc6j`.

Repository-relative restored paths and SHA-256:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🎨️cell-style/🦀️.rs`: `3f7b8996770cf319f610c9f7b5a17287fe51ddafd4a68c7f99b681cc8f812545`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/🦀️.rs`: `2206d516891d48b355f24b44c566f36ba18772eb9abda15faa1ed59b1d395e80`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🔤️cell-text/🦀️.rs`: `30ac5890c1fce8222e8a9ad1cd854093ef7e379410fc1192d4046a081102cd1f`

The native source evaluator with normalized WASI p2 and Darwin cfg produced zero unresolved modules across 60 source records in each production (`20261227T054517390Z-96113-om3r2f`) and cfg(test) (`20261227T054452084Z-95096-0r7s1f`) runs. These are source-closure checks, not Rust compilation or behavioral tests. No compiler build was started.
