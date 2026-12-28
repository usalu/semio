# Proof of concept source recovery

The ordinary root browser build failed during import loading because shared source files were missing. The first failures were the unit-cache loss and stamps modules, native image detach census, and fleet store-read notice. The Block component compiler was already running from a held release snapshot and was left active.

The ticket’s literal import scanner followed the root command and Block Vite entry. The recovery script queried g1-m10 and g1-m20 through the closed fleet read gate. It verified each payload’s byte length and SHA-256, required an importing peer file to equal the live importer, and used exclusive creation. It skips mismatched or contested bytes.

- First pass restored 16 exact authored sources (`20261227T033341799Z-5947-krb2p5`).
- Second pass restored nine exact sources and schemas (`20261227T033425218Z-7406-j5mqwr`).
- Third pass restored three preflight schemas and localized text resources (`20261227T033505069Z-9116-rqinhm`).
- The final scan examined 5,798 paths (`20261227T033535024Z-10396-bqcsm4`). The only remaining reported path was `x.mjs`, an illustrative URL in a documentation comment (`20261227T033553795Z-11513-13uk5p`).
- The three ordinary browser-build session tests passed with 14 assertions after recovery (`20261227T033535025Z-10397-fgn1v7`).

The literal scan covers explicit extensions in relative imports and URLs. It does not replace execution of the actual release builder. The unrelated `x.mjs` example was left alone.
