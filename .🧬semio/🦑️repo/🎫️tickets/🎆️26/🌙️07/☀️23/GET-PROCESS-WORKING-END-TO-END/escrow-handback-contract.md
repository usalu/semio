# Escrow handback contract

Retained Hub source `3e4939b8adfe` failed with E0599 because the receiving context asks the original return escrow table whether a full table is awaiting handback, but the owner no longer exposed that query. The restored owner query recognizes a settled row whose publication has not been acknowledged or whose acknowledged snapshot is still borrowed. It excludes live claims and cells fenced by a staged or guard owner. It changes no row, receipt, acknowledgement, or reclaim authority.

Language-neutral vectors cover free, live, unacknowledged, borrowed, acknowledged, guarded and staged states. Ajv validation and an independent SQLite evaluation passed eight cases (nine assertions). Rust tests cover those vectors and a real reserve, settle, exact handback and reclaim lifecycle, including rejection of an incorrect revision. Rustfmt parsed the changed source. A native type-check and Hub retry remain pending.
