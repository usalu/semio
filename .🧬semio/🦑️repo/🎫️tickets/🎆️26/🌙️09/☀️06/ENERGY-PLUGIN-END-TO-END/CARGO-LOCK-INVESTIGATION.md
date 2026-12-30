# Energy model Cargo lock investigation

The two exact test receipts 20261227T160257242Z-75775-rcuktb and 20261227T162415463Z-6359-q6q1uz failed at Cargo lock resolution. The live model Cargo.lock was last modified at 2026-12-27 23:59:48 UTC, after both runs began. `repo limits` on the model manifest reported no manifest or lock inconsistency. The lock contains quick-xml in the editor dependencies.

The authoritative `repo cargo --store=shared --configuration=prototype -- metadata --locked --format-version 1 --manifest-path .../Cargo.toml` is queued for host capacity; this check and both exact tests remain unverified until Cargo is admitted. No lock file edits were made.

The first metadata run (20261228T010256738Z-69857-hefybc) was cancelled while waiting for capacity; the retry is 20261228T010507790Z-75094-58po7r.

The second run was cancelled before admission. Offline retry 20261228T010848714Z-94750-covjjm was launched with `repo cargo --store=shared --configuration=prototype -- metadata --locked --offline --format-version 1 --manifest-path` and remains queued for capacity.

At 01:46 UTC the offline request's receipt became terminal `abandoned` after 2,258 seconds, with process 94750 gone. Its retained log only reached the machine-capacity wait and contains no Cargo output. The current lock therefore remains unverified by Cargo. The separately owned EPW natural-codec suite is a different crate and has its own queued run.
