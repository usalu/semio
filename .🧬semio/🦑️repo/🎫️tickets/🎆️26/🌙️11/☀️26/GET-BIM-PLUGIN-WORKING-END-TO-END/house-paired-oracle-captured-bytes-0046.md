# Paired oracle byte capture

The BCF and IFC paired oracle reads each input once, at most 64 MiB apiece, and gives those captured bytes directly to ZipFile and to IfcOpenShell `file.from_string` respectively. The IFC must decode as UTF-8. After both genuine independent parsers and correlation checks succeed, the oracle emits SHA-256 of those same captured inputs. The runner requires exactly one oracle report and requires both reported hashes to equal its own before and after file hashes; it then checks served receipt and manifest again and writes the pair receipt. A change and restoration during the oracle is thus detected if it affected what the oracle parsed. The 64 MiB per artifact limit is a deliberate fail-closed memory boundary and may reject larger legitimate future exports; no full browser export was measured here.

The focused regression rejected mismatched oracle-consumed hashes in red run `20261211T004453664Z-90504-zh3or6`. Runner and handoff suite passed 27 tests in `20261211T004535091Z-91244-juexnn`. The real installed IfcOpenShell 0.8.4.post1 parsed the existing synthetic pair and its reported hashes matched Python hashlib; an altered selected GUID was rejected in `20261211T004559629Z-91626-3gtimw`. Existing semantic checks in `20261211T004611901Z-91843-1lulht` passed six corrupt BCF controls and reproduced the historical IFC linkage failure. Synthetic success is not a product acceptance result. No browser, publisher or build was launched.

## SHA-256

- `bim-acceptance-runner.mjs`: `2d857abe967b065c7d872cf45dfff3e19aca96f7a6a1b7ad6187298035606f9d`
- `bim-acceptance-runner.test.mjs`: `5f857b43ef19c8497255874c5b24bac3240127f63e45a089188d603114fdd100`
- `bim-house-exports-oracle.py`: `471fd934fd97882408d482c06eca65931adc907c3ae0da83ee072d1028770ed4`
- `bim-house-paired-oracle.py`: `a370aa2e4811ed4bc55288b92619eb0b2c40049fdbb5fbdb052c8e7236aa6d52`
