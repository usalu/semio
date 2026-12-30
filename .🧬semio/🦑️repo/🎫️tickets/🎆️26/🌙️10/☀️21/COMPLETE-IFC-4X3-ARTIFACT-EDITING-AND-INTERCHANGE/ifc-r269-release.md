# R269 standalone IFC editor release

R269 is staged in the Pages checkout. The eight-file inventory totals 6,628,315 bytes with SHA-256 `46abffdd241aa79bd9c5be7f342b5f149f58892ddbd89da2f1382bde43157df9`. The user retains commit and push.

Creating a property on the same selected IFC4.3 owner now refreshes the property list while keeping existing inspector drafts. Browser coverage includes pending Name, valid and partial invalid geometry input, a pending earlier property value, focus, history confirmation, and native export containing the authored property. The previous R267 candidate reproduced Name draft loss during creation (`20261229T230232331Z-55142-8qptmn`). Exact R269 Chromium passed 5 tests with 50 assertions (`20261229T230726699Z-67670-g9rgri`). [Property creation evidence](ifc-property-create-drafts-release.md)

Strict candidate and ordinary validation passed (`20261229T230703023Z-66752-vbapzm`, `20261229T230815174Z-69560-pabp9a`). Two independent bundles authenticated (`20261229T230714606Z-67234-g0o4aa`). The guarded source plan `c5ad8326abbb670d220b98dbcf10ddc799eb25546a86c22f4cb5790d0ed5893b` applied successfully (`20261229T230759498Z-68883-sncuyq`), and the ordinary build matched all authenticated bytes (`20261229T230822185Z-69862-obealk`). Checkout staging and independent comparison passed (`20261229T230830964Z-70618-6prnfy`, `20261229T230835156Z-71265-oj7kr5`).
