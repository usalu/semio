# Worksheet removal planning

Forward worksheet removal now skips building the structural inverse when the caller only requests the diff. The inverse path still captures the exact removed document, relationship and content-type positions, and changed workbook metadata. Forward and inverse planning share placement and reference validation. The inverse of the structural inverse still collects formula follow-ups without preparing an unused structural inverse of its own.

Formula follow-up inverses are accumulated in their original mutation groups and then emitted by reversing groups once. The previous implementation prepended each group into a growing vector. The order inside each group is unchanged.

The actual inverse-slot construction and group-order expression passed an isolated native probe with modeled XML and Store values. The structural clone witness saw no copied cells during the forward plan and all 4,096 cells when building undo. XlsxWriter and openpyxl independently confirmed the populated workbook fixture and surviving sheets and formula. The authored integration law checks full mutation apply and exact snapshot restore. Its complete repository and mounted execution remains pending.

[Native removal and independent workbook probe](./worksheet-removal-native.py)
