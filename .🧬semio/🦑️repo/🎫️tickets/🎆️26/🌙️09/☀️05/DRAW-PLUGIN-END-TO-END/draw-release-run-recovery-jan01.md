# Draw release run recovery

The previous managed producer, staging, acceptance and promotion receipts were missing from the local run store. The process listing showed no corresponding live jobs, the required candidate manifest was absent, and the Pages checkout still held the installed preview. The previous native navigator test had an explicit abandoned receipt with its original PID gone. This is a new invocation after confirming lost handles.

| Stage | Current managed receipt |
| --- | --- |
| Native browser descriptor and Wasm | `20270101T044759288Z-88651-wbs5j1` |
| Draw frontend release | `20270101T044802641Z-88793-wvlbvq` |
| Independent candidate staging | `20270101T044815373Z-89545-924zn6` |
| Pinned Pages browser acceptance | `20270101T044821341Z-89916-g9hrrm` |
| Verified Pages promotion | `20270101T044827437Z-90348-nu7uih` |
| Native navigator, rotation and wheel test request | `20270101T044859928Z-93161-1ljt5g` |

All five release processes were live when checked in `20270101T044846284Z-91992-em5gg6`. The producers initially reported memory admission waits. The staging, acceptance and promotion scripts now pin these exact replacement receipts and retain the same source, manifest, and installed-byte verification. Their 9 Python tests passed, and the 3 independent source policy tests passed. The full candidate and Pages handoff remain outstanding.

[Forced takeover probe](draw-force-copy-pages-probe-dec30.md)
