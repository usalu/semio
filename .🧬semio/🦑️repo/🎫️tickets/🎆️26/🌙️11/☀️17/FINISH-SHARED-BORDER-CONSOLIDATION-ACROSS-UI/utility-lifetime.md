# Utility lifetime and activation ownership

## Window requests

The browser used a program's refresh cache to remember the highest requested utility revision for each window. Closing a window and reusing its ID could suppress requests in the new window. The [lifetime trace](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️requested-utility/lifetime.json) reproduced the missing final two writes. The ledger now retains live windows even if omitted from a particular paint and drops retired IDs. The first sight of a replacement window only records its revision.

Native refresh previously forwarded the request directly to the utility register. The dock now resolves the mounted pane and checks that the current refresh belongs to its primary program. A change requires both an app registration and a reference on the addressed window kind, just as a toolbar click does. An invalid newer selection consumes its revision, so changing the utility under the same revision cannot replay it. Explicit clearing is allowed for the owning pane.

## Effects

Native action, command and refresh dispatch now carry the emitting session into the effect queue. Tool assignment requires one matching controller and program instance and a declared app tool. A utility effect must resolve back to that same program through the mounted pane. An invalid effect is skipped independently so another valid change in the batch can still take effect. The [effect vectors](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧰️utility-assignment/🧪️tests/🧫️fixtures/effect-owners.json) cover stale instances, wrong plugins and controllers, unknown controls, a retired pane and valid assignments.

## Evidence

- The [focused browser run](vitest-utility-lifetime.config.ts) changed from one failure to six passing tests. The wider renderer selection passed 965 tests in 48 files, with duplicate Three.js warnings. The type checker found zero errors among 1,257 selected sources from 8,275 files.
- [SQLite](utility-lifetime.py) independently returned the five expected writes and seven expected tool and utility pairs. The browser test exercises the lifetime trace. The effect trace targets the Rust integration suite.
- The [Rust parser](native-search-parse.cjs) accepted 43 files. The [isolated Rust harness](utility-native.py) passed. The five writes were cut, select, clear, select and cut. It uses the real admission and revision methods with small stand-ins for the surrounding shell. It excludes the later effect changes.
- The [linked navigation test](native-navigation.md) is being retried after correcting the frozen-column call. It targets search confirmation. The native utility and effect integration cases have not run. The platform and editor matrix remains open.

See also [save and history ownership](window-save-ownership.md) and [utility focus](utility-focus.md).
