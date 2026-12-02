# Native scene paging capability

Both native WGPU per-window render paths advertise the scene receiver on the window-projected view with the exact body resolved from the mounted session kind. The shared shell-dock helper checks the projected window identity, removes stale support markers, and inserts one body-scoped marker with absent open and zero offset/rows. It respects the view request bound and never evicts a parsed active resource request to create space; when every slot is such a request, paging is not advertised. The browser WGPU target does not call this native helper.

The feedback route parses resource identity, validates its owner against the mounted window, checks current candidate or presented generation, and schedules it against that window body. The resource consumer validates manifest ownership and exact bytes/hash before handoff. This source trace is not proof of end-to-end rendering.

The four-case language-neutral fixture covers matched and mismatched windows, full ordinary requests, and a full active resource request list; the native unit test consumes the fixture and checks marker shape and page preservation. Python JSON validation independently confirmed the case expectations. Rust syntax and native tests have not run: repo rustfmt admission queued behind a 3584 MB Cargo request while capacity was warn with negative spare; the owned attempt was cancelled. No integrated build was started here.

The pinned nightly formatter subsequently parsed all four changed Rust sources through the repository’s light tool runner. This verifies syntax. The assembled native binary, owning Rust unit test and GPU runtime receipts are still pending.
