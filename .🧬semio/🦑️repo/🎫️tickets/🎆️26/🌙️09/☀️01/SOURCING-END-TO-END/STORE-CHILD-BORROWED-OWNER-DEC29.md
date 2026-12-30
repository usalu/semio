# Store child borrowed owner preflight

Current `🏪️store/🪆️child/🦀️.rs:101-102` unconditionally declares `#[path = "🔎️borrow/🦀️.rs"] mod borrowed_owner`; line 135 delegates `local_owner_ref` to it. The field is an optional `Arc<dyn Any + Send + Sync>` (line 86), and the method returns an exact typed borrow (133-135). The corresponding test module at lines 97-99 names `🧪️tests/🔎️borrow/🦀️.rs`. Both paths were absent in live source at 20:28 UTC and in the two previously recorded local cut roots 1da92ba12605 and 0dfdfb18e5e2. A bounded framework and Sourcing text search found no separate implementation of the helper. No generated include or conditional compilation covers the production declaration. The current agent roster exposed no separate Store-child owner; this does not exclude other external authors.

The parent owns remediation. No source changes, compiler, or heavy run were made in this audit.
