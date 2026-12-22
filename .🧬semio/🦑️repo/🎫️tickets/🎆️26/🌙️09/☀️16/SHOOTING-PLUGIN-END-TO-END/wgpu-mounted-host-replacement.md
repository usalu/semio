# Mounted raster host replacement

A frame can replace host A with host B while the issuer still owns A’s staged row. Waiting for the new host’s surface inside the map borrow leaves A’s row permanently occupied. The frame now reconciles the staged row before binding its cursor or borrowing the new surface map. The scene-state owner validates the original issuer, admits the bounded host and map lookup work, and runs its existing paid offer, surface cancellation and row-retirement ladder against the saved original host. A foreign issuer receives a pending result without changing row or cursor.

The language-neutral `row-host-replacement.json` describes empty, same-host, replaced-host, continuing-close and foreign-issuer cases. SQLite independently reproduced all five decisions. The existing Rust row test consumes those cases; it remains uncompiled. Tree-sitter parsed the changed row owner, its facade and interpreter source without syntax errors. No heavyweight build was launched.
