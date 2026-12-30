# ISO Selection Identity Check

Base WASI ff4eba failed in the text and binary codecs because removal carries an expected row identity. The source inspection also found that the cold diff previously substituted the current row identity from the positional index, while inverse construction required the request's actual identity. A stale position could therefore remove a different row and produce no matching inverse.

The cold diff and inverse now use the same validated row at the supplied position. Both require a nonempty explicit identity and exactly one matching row in the selection. Only a validated removal emits a keyed row step or prepares the corresponding restore at its original position.

The [neutral vectors](iso-selection-target-law.json) cover the matching row, an identity that moved to another position, a duplicated identity, an empty identity and an out-of-range position. The [independent SQLite check](iso-selection-target-law.py) agrees on all five cases. Its source gate failed before the edit (20261221T002846693Z-23905-jjyjd4), then passed against diff and inverse (20261221T002946181Z-27368-kqcxss). The live owner hashes are recorded in 20261221T002929839Z-26431-lomb77. The held release build supplies the actual integration verdict.
