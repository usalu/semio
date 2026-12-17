# Retire Dashboard Hidden-Session Markers

Closing a dashboard output window records its session ID so later receipts leave the window closed. When the daemon retired the session, the dashboard removed its row and replay bookkeeping but retained the hidden ID. Repeated closing and retirement therefore grew a separate ledger even when the daemon kept only its 128-session roster. Closing an output already retired by the daemon could also create a marker without a tracked row.

The terminal now removes the hidden ID on `SessionRemoved`. Closing an output records a hidden marker only when the corresponding session row is still known. Close and retirement still leave other tracked hidden sessions intact.

The ticket's `dashboard-session-hidden-retirement-probe.py` compiles the live session map, native close path, and authoritative removal branch. It supplies the retained-session constant from the daemon journal source. The five closed neutral traces in the session fixtures include sustained churn at that bound, late close, repeated removal and ordinary hiding. The independent SQLite oracle models the marker-to-session relationship using a cascading foreign key.

- Before the repair, the 16,384-close trace retained 128 session rows and all 16,384 hidden markers. Of those markers 16,256 were orphaned. The late-close case also created an orphan. Repo run `20261217T082135154Z-53008-xo11c3`.
- After the repair the same trace peaked at 128 markers and ended with zero orphans. All five exact Rust cases passed in a 384 MiB Repo grant on pinned macOS Rust and SDK 26.5. Repo run `20261217T082211595Z-53707-1kzr02`.
- SQLite matched all five traces in `20261217T082147094Z-53215-w8rvot`, and Ajv validated the fixture and schema in `20261217T082219242Z-53836-tszphf`.

These counts qualify the observed retirement path while connected. Rows with no authoritative retirement, such as locally cancelled starts, retain their separate history lifecycle. Live process RSS and dashboard socket behavior remain unmeasured.
