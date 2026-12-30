# Source snapshot wait control, 15:15 UTC

No documented `repo run` flag was found to shorten outer source-capture disk admission while retaining its normal hard requirements and fallback. `repo run --help` documents `--source=live` but says the graph still comes from a snapshot; `--snapshot` accepts only `last` or the exact prior digest, subject to same-task roots and a free retained lane. The `SEMIO_SOURCE_SNAPSHOT_REUSE=last` documented alternative captures anew when reuse fails; it is not a wait limit.

The repository disk admission implementation calls `awaitDiskWatermarkV1`, whose policy has `admission.maximumWaitMilliseconds`; timeout gives control back to the subsequent admission, which still judges the disk. This internal policy value is not a documented per-run CLI option, and no policy change or guard bypass was attempted. This read-only check did not launch a build.
