# Paint dependency regression

Direct live scan of all .rs and .toml under 🧰️framework/🔨️modules/🗺️surface/🎨️paint found only three references: parent 📦️packages/🦀️rust/Cargo.toml:38-39 declares document and stroke, and :48 repeats document with testkit for dev. No current source use of either crate name was found under paint. This is bounded evidence, not proof about every workspace consumer or concurrent work.

Official fleet listing at this audit again found both exact package directories missing on g1-m10 and g1-m20. Earlier search also found no package on m01, m02, m05, m06, m07, m08, m11, m12, m14, m15, m16, m17, m18 and m21; m04 and m13 were inaccessible. The prior audit also found neither exact manifest in local retained implementation cuts. No authoritative matching package was established. No paint file was edited.
