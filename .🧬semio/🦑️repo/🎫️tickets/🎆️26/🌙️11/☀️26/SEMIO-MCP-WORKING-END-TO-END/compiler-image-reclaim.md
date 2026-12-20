# Compiler Image Reclaim

The native writer waited for 4.25 GiB free in the mounted compiler image. At the request, `df` reported 25,164,800 KiB total and 3,731,688 KiB free. The native single-flight owner was asked to reclaim the calculated shortfall plus 128 MiB:

`repo cache gc --area=cargo-unit-hashes --store=/Users/ueli/Documents/semio/.cache/b/r/m/u --capacity=25768755200 --bytes --reclaim=876371968 --language=en`

It removed one stale unit hash in `qf3ff80`, reporting 24,576 bytes; no lanes or incremental sets were removed. It reported `q150d73` held by a compiler. The subsequent volume measurement was 3,698,520 KiB free, lower because concurrent compilation continued. Both `q150d73` and `qf3ff80` remained present, as did published `6d3390d7b4aeb20c3436/prototype/semio-os-mcp`.

The old `q994fb1` lane has a recorded 3,443,592,254 logical bytes, no live markers or restart hold in its lane record, and a point-in-time `lsof` listing found no open paths beneath it. However it contains an empty `semio-cargo-provenance` directory and two `lane.ledger` destination markers. Native `lane_removal_unencumbered` fails closed when any such custody marker is present; these require their real owner and cannot safely be discarded by this investigation. The native collector did not select the lane. No image was detached and no manual lane removal was attempted.

The existing TypeScript pool owner settles authenticated bindings and destination evidence through `retainRemovedLaneV1`, under the lane claim, before removing a lane. The shared claim now also checks actual compiler locks and process-file census under that claim; unsupported lock checks retain the lane, and a failed check releases the claim. Its existing regression was red before the fix and green afterward: five tests and 25 assertions, including a language-neutral fixture checked against SQLite and a live working-directory process.

Managed `repo tools exec --light bun` run `20261220T084255108Z-67918-olct5n` invoked that real pool owner for exactly `q994fb1`; it validated and published its custody evidence and returned `removed:true`. Free space rose from 3,698,520 to 5,353,332 KiB while other work continued. Active lanes `q150d73`, `qf3ff80` and the published MCP executable remained present. No image was detached.

Automatic compiler headroom recovery now measures the image before and after the native single-flight collector, then asks the existing custody-aware idle-lane shedder only for any remaining shortfall. It uses actual volume readings, propagates cancellation, reports each removal, and retains the native collector's running status if no lane is shed. An unmeasurable image is not shed on a guess. Existing fallback tests changed from red to green: three tests, 19 assertions. The pool admission suite passed seven tests and 101 assertions; the guarded-lane suite passed five tests and 25 assertions.

Under later host pressure, the same issued pool owner removed only old descriptor lane `q3b712b` (managed run `20261220T085359229Z-15461-zp0vgg`, `removed:true`). It had no live marker, restart hold, open-file match, or outstanding ledger files; the owner took the claim and validated its target evidence before removal. Inner image free rose from 4,773,064 to 6,558,744 KiB, and host free from 16,110,520 to 17,249,128 KiB amid concurrent writes. Both active lanes and the published MCP executable remained present.

The resumed Note model retry waited at 3.96 GiB of its required 4.00 GiB. The existing pool owner retired only idle release lane `qae70e2` in managed run `20261220T095901815Z-73071-70rt83`. Compiler image free rose from 4,250,603,520 to 4,710,404,096 bytes. Both working lanes, the warm gateway lane, and the published MCP executable were present afterward. The original Note process resumed its next Cargo generation in the same held `p103b0c` lane.

While the gateway compiled, the normal cache-plan command stopped at a native creator state check before it produced a plan. The native compiler unit collector dry run found zero reclaimable bytes and recognized all three lanes as held. A separate age and open-file audit found 39 abandoned random setup staging directories. The setup publisher always removes that random staging directory on exit, and these directories were older than 72 hours, untracked, unmounted, and had no local open-file matches. Retiring exactly those directories increased host free space from 16,004,849,664 to 16,344,395,776 bytes in `20261220T102734805Z-22713-86ld7z`. The compiler image and active lane were untouched. [Scoped staging check](retire-abandoned-setup-staging.py)

Two known quarantines of writes to an unmounted compiler mount directory had remained in the loose cache for more than six days. I checked the exact directories against the mount table, attached image inventory, open files, and tracked paths, then retired the two stale trees. Machine free space increased from 15,971,487,744 to 16,179,392,512 bytes in `20261220T102851178Z-25784-7esnbh`. The live image is at its canonical path, separate from both proven abandoned trees. [Original stray-writer investigation](🔎️unmounted-image-writers-2026-12-13.md)

I retired three idle generated coverage or description output directories older than 72 hours after verifying their files were untracked, unmounted, and had no open handles or Markdown reports. Host free space increased by 132,435,968 bytes in `20261220T103820521Z-44511-329mza`. The active probe output and authored reports were outside those directories.

Six Cargo stream logs from three older failed Note component runs were archived to gzip in place. Each archive decoded to the original bytes before the source log was removed, and each original report, unit graph, provenance and timeline stayed in place. This freed 181,637,120 bytes inside the compiler image in `20261220T104530586Z-57459-sqpfri`. The three passes ended with package status 101 and had no model staging receipts.

### 11:05 UTC capacity recovery

The 11:05:28 UTC owner check measured 6.148 GiB free in the compiler image and 16.327 GiB on the host. A later directory inspection confirmed only `p103b0c` and `qf3ff80` remained, after earlier measurements had also shown the active GIS lane `pf99e3`. This ticket issued no retirement against that lane and has no receipt establishing who reclaimed it. The protected Note lane still has the same captured-source identity and its hold extends through 11:35:28 UTC. The gateway retry ran through normal scheduler admission with the recovered space.

The active maintenance script currently registers only `reset`. Its exclusive owner retires the whole recomputable image. The online owner only kicks existing cleanup inside a shared lease. No supported payload-preserving expansion of the mounted compiler image was established.

The Note lane owner renewed the same guarded hold through 11:54:25 UTC in `20261220T112423247Z-16923-s3et7b`. The lane's source marker and build artifacts remained in place while the dependency installer rebuilt its separate image. Free space measured 31.052 GiB on the host and 5.966 GiB inside the compiler image.

The Note lane owner renewed the same guarded hold again through 12:14:56 UTC in `20261220T114455214Z-37828-8dm72l`, using the now restored standard dependency environment. The compiler image had 5.942 GiB free, the Products image had 3.285 GiB free, and the host had 21.679 GiB free.

The guarded Note hold advanced through 12:38:47 UTC in `20261220T120845845Z-72799-8oc25i`. The held source is unchanged. The compiler image had 7.887 GiB free, the Products image had 3.285 GiB free, and the host had 21.430 GiB free.
