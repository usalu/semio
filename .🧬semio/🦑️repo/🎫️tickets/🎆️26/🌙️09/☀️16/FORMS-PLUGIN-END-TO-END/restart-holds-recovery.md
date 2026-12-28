# Compiler restart-hold source recovery

The native descriptor and NodeGraph owners failed because `🔄️rebirth/⚙️ports.ts` imported a missing `restart-holds.ts`. The importer delegates funded child retirement to this guard, which rejects retirement while lane restart promises remain active.

Signed reads from g1-m18, g1-m21 and g1-server agreed on the authored guard SHA-256 `510c2865228cfd6eed20941d8b4c16c93d0172434aa839d5257eaf248bc4f41f` (receipts `20261227T013129040Z-36738-bgwfmf`, `20261227T013132818Z-36831-hclnhm`, `20261227T013124448Z-36604-cn1zil`). The local and signed m21 importer matched SHA-256 `5c44ae55978068b9163abfcf90f5f7edc1ce94607199991dad7a93ef1ea2cdb3`. The exact guard was restored using exclusive creation.

The guard's authored test, neutral fixture and schema also matched signed m18 and m21; their exact files were restored using exclusive creation. The focused Bun test passed 2 tests and 12 assertions, including real lane metadata and unexpired holds (receipt `20261227T013421997Z-41770-mxov7k`). Importing the actual ports module succeeded (receipt `20261227T013248901Z-38783-5y6aui`); existing rebirth and allocation suites passed 34 tests and 200 assertions (receipt `20261227T013248905Z-38782-iulgoc`). No native build was started by this investigation.
