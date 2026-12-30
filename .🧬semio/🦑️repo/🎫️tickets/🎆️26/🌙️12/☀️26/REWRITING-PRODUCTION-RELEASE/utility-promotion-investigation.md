# Utility promotion investigation

The failed canonical run `20261228T034255051Z-69026-u1zpvu` recorded source snapshot `fa0c8e78d1017b707ecf447db2dab39dec6802ffe6e63090d462c7b363548132` and separately pinned the repo tool entry at `05790383485c`. Its output contains no promotion event or exact bound utility-generation digest. Consequently the source snapshot alone cannot establish which host implementation executed.

The retained kernel receipts show older host endpoint content `0878078a4d4df8738134a9d4fdfa8af29bfad3bb37d4a7bdbc30d736a4d1ad68` in generations `2b616c7867ea`, `c2a2f28bfc94`, `d3e304835938`, and `d46f085a998b`. Generation `70552f1abc35` was created at 03:22:50 UTC on 2026-12-28 and records host endpoint content `83180d7fdd87d015b0a5d9954a9c5e8e0bdc6ed0117f37ee3351c7aa51fd008b`. These retained receipts do not prove which generation the failed run bound.

The coordinator independently identified the explicit `SEMIO_REPO_SEAL=promote` policy and confirmed newer live utility and task pointers containing the corrected endpoint. A new canonical run is needed to verify the result under the new pointers; the earlier failure must not be interpreted as proof that the corrected source itself fails.
