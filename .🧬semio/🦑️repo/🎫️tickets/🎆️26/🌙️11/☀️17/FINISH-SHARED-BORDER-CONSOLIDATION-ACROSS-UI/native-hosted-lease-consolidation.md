# Native hosted window lease ownership

Hosted bodies now use the same concrete window ID to lease map as primary bodies. The primary refresh retains every previously mounted hosted ID while pruning its own obsolete windows. It rejects a collision between existing or requested hosted IDs and primary dock IDs. Exact owner witnesses require the requested session and retained window body, and a primary owner cannot borrow a hosted sibling.

A same-window revision retires only that leaf; other retained primary and hosted peers survive. The prior application tool and mode remain available if rendering fails, and retry preserves peer windows. Owner replacement continues through the bounded document retirement registry; a refused retirement restores the exact owner. Fixture teardown uses the unified window map. This change does not enable new pane creation.

Source-extracted production Rust agreed with SQLite on seven body-owner cases, seven hosted refresh cases (including peer revision and failure/retry), and seven witness-owner cases. A collision refusal was also checked in the refresh harness. Full Cargo and real native rendering have not been verified by this slice.
