# Artifact explorer group order

The group tree previously searched all groups for each row and scanned them again for its children. The Artifact panel builds the tree projection before applying the visible window, so a large document paid that cost even when only a few rows were visible.

The projection builds a child index from the page once. Root and nested siblings keep their authored order, enclosing groups appear before their descendants, and unnamed rows keep their authored ordinals. Orphaned groups remain absent from the projection.

The independent SQLite recursive query and the actual Rust row function agree on the neutral nested fixture. For 1,024 top-level groups, the earlier implementation made 1,575,424 model reads in `20261228T040122298Z-93843-2n1tc2`. The current function made 2,048 in `20261228T040144326Z-94646-8ocv8n`. The instrumented check counts model reads and does not depend on machine timing. The native panel suite also has a regression for the fixture.

The visible group row still serializes its member frames into a fixed-size interaction target list during rendering. When the members exceed that list, the row can be renamed but cannot be selected as a group. A compact page-and-group command can resolve the current membership on activation through the existing interaction selection effect. Acceptance should cover a group larger than the fixed UI list, nested membership across layers, pointer and keyboard activation, and a membership edit between render and activation.
