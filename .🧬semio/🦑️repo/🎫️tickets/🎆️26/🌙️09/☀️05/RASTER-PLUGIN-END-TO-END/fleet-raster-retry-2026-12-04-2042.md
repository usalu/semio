# Raster Cross-Platform Retry, 20:42 UTC

The current `repo fleet run` command accepts architecture-qualified execution platforms. After discovering that syntax, I submitted the Raster decoded-image test to `linux-x64`, `linux-arm64`, `win32-x64`, and `win32-arm64` with 90-second bounds. All four refused before work assignment because fleet observation was incomplete. Individual status inquiries for g1-m04 and g1-m05 likewise could not verify either worker because the workers, fleet and rates readers did not finish successfully. No signed execution receipt or cross-platform test verdict was produced. The managed browser rebuild and native macOS rerun continued locally.

Signed dispatch request run IDs: `20261204T204248078Z-59934-341g26`, `20261204T204248078Z-59935-k45ez0`, `20261204T204248078Z-59936-dp7xnq`, and `20261204T204248078Z-59937-ijqqwi`.

## 23:08 UTC Follow-up

The bounded signed requests for `linux-x64` and `win32-x64` again stopped at incomplete fleet observation before either worker took the composition test. Run IDs `20261204T230841547Z-26474-t9plty` (Linux) and `20261204T230841547Z-26473-2mks77` (Windows). This produced no new cross-platform execution receipts.


## December 5, 00:29 UTC Follow-up

The same architecture-qualified Raster decoded-image test was requested for Linux and Windows again. Both signed runs ended with incomplete fleet observation before assigning a worker. Run IDs were `20261205T002909690Z-91845-os63uk` and `20261205T002909690Z-91846-j4g6ji`, respectively. The installed tool registry found no local Docker executable. The native macOS rerun continued in its existing capacity grant.


## December 5, 01:43 UTC Follow-up

The Linux request reached worker g1-m04. It declined the test because its host reported memory pressure and insufficient headroom. The Windows request produced no worker assignment and returned the fleet diagnostic `test`. Run IDs were `20261205T014354529Z-31963-82r012` and `20261205T014354529Z-31962-x6di4c`, respectively. Neither request produced a test verdict.


## December 5, 02:11 UTC Follow-up

The requested Linux ARM64 retry stopped when the cache health endpoint returned HTTP 503. The Windows ARM64 retry reached worker selection and returned the diagnostic `test` without assigning a worker. Neither produced a cross-platform execution verdict.


## December 5, 02:28 UTC Follow-up

Linux x64 also stopped at HTTP 503 from the cache health endpoint (run `20261205T022820882Z-98506-hek6zs`). Windows x64 stopped without a test worker (run `20261205T022820904Z-98505-a3uvci`). The Raster decoded-image composition fixture did not execute on either platform.


## December 5, 03:10 UTC readiness

Both named workers had fresh heartbeats. Linux g1-m04 reported tools stage 4 of 5 and Windows g1-m05 dependencies stage 3 of 5. Their visible readiness rows carried no memory observations. This check reported worker state only. The latest signed Raster execution verdicts remain the unsuccessful 02:28 requests.


## December 5, 03:19 UTC follow-up

The updated worker check was followed by bounded Raster decoded-image requests. Linux x64 again returned HTTP 503 from the cache health endpoint (run `20261205T031844133Z-61208-y3awk8`). Windows x64 again stopped at test-worker selection (run `20261205T031844133Z-61209-i1za7q`). Local native and managed browser builds continued independently.

## December 5, 04:48 UTC follow-up

The signed Linux x64 and Windows x64 decoded-image requests again stopped at incomplete fleet observation. The fleet reader could not read all worker readiness records, so neither request assigned a worker or produced an execution receipt. Run IDs were `20261205T044827605Z-29726-e6oumy` (Linux) and `20261205T044827607Z-29725-7h6dnj` (Windows).

## December 5, 05:38 UTC follow-up

The signed Linux x64 and Windows x64 decoded-image requests again stopped at incomplete fleet observation. Neither assigned a worker or produced an execution receipt. Run IDs were `20261205T053826022Z-2223-r3otc8` (Linux) and `20261205T053826022Z-2222-8q0j1e` (Windows).

## December 5, 07:45 UTC follow-up

Linux x64 reached g1-m04 and the worker declined the signed Raster smoke due to memory pressure. Windows x64 did not select a test worker. Neither produced a test execution result. Run IDs were `20261205T074527138Z-27560-75cg28` (Linux) and `20261205T074527138Z-27559-gz082r` (Windows).
