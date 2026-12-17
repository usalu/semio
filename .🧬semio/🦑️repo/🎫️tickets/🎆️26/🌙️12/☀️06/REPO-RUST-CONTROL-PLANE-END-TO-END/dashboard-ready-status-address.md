# Dashboard task readiness classification

Overview classified a running task as ready when its session record contained any address. The same row's Open ready action already used the browser readiness verifier. A malformed address could therefore enter the ready filter and receive the ready glyph without an available open action.

The task status label, status filter and status glyph now share the existing ready-address predicate with the action. An ineligible address leaves the running status visible. This change only affects dashboard projection.

The language-neutral task-status fixture adds empty, non-HTTP, incomplete, valid HTTPS and stopping vectors. The mounted test covers filter results and running/ready glyphs in English and German. SQLite reproduced all expected filter sets, and a standard URL parser confirmed address classification for the added vectors. The source probe checked both projections before and after the edit. The mounted headless Rust test remains unrun. No dashboard process or compiler ran.
