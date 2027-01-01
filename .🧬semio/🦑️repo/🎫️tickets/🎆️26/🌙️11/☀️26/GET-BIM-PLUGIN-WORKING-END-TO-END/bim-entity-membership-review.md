# Authored entity membership

Exact am/01 additive review: `bim-entity-membership-review.json`, SHA-256 967ef68ff19f5de6b8bf494784712c6a35f4fb139acc6cd75703859f10cd6e3f; objects under `🗑️generated/entity-membership-objects`. The row type is the actual source compiled by the viewer's row-types facade. The review adds a nonallocating collection membership callback to the common kind macro, notation macro, and every explicit frozen entity row (four coordination, three sheet, two frame, three drafting), and switches kind_holding to it.

Every audited old name callback has presence exactly equal to collection membership: names may be empty, clipped, formatted, derived from a view or otherwise computed, but each callback's outer operation is get(id).map(...). Ordered lookup still selects the first table row on ID collision. In particular, drafting Detail's nested match changes only the returned text and does not filter membership. The common and notation macros use the same source collection for the new predicate and old name.

The language-neutral fixture covers an ordinary entity, a library entity, empty and 64KiB names, an ID collision, empty content-named note and a missing ID. The staged Rust test also compares every demo row's predicate with its former name-presence behavior. SQLite and AJV validated seven fixture cases independently. Tree-sitter parsed seven of nine Rust postimages; the two macro source files have parser errors identically before and after the edit. No Rust compiler, allocation probe or mounted product test has run. The underlying RetainedOrderedMap contains_key delegates to search and does not clone a name.

The live checkout uses a different unsplit macro layout. It was not changed while the frozen release candidate and shared build are active.
