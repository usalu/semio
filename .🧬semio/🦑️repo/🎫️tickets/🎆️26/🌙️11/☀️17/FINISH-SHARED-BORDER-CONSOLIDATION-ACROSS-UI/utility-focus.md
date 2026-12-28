# Utility ownership, focus and replay

## Window identity

Both utility builders now require the owner at construction time. Each toggle carries its utility ID and window ID before grouping. Neither renderer needs a second pass that rewrites nested callbacks. Both builders use the first declared group label, including a label supplied by a later member. Native grouping no longer searches the full utility catalogue for each group.

Browser controls preserve the version they observed, including zero. The native rail also emits a version. Native dispatch checks the observed version before changing state or forwarding a stale press. Active utility changes, Escape and changes made when restoring a tutorial snapshot advance the affected window’s version. Idempotent writes preserve it. Retirement clears the window’s version and page position. Direct assignments from the host can still select a utility explicitly.

## Keyboard and tutorial targets

A pager control ID carries a destination and the complete window name. On activation the next paint moves keyboard focus to the first newly registered control in that window. Other editors, unrelated controls and focus that has already moved elsewhere are left alone. A collection that shrinks beyond the current offset retains a way back to page one.

Every utility button, toggle and group now registers its own window-specific tutorial rectangle. Only the active editor also supplies the short utility name. Previously the last painted window could replace the target.

## Evidence

- The new grouped ownership test failed before implementation. Bun then passed both action bus tests with 21 assertions. SQLite independently produced the owner and utility pairs in [the fixture](../../../../../../../🧰️framework/🔨️modules/🎯️action-bus/🧪️tests/⌨️shortcut-tooltip/owners.json).
- The [registry suite](vitest-utility-owner.config.ts) passed 56 tests. Its replay trace exercises the browser register with the same version twice, a fresh version and an older click after clearing. The native pointer test reuses actual hit objects for this trace.
- Four suites passed 46 tests. Chromium checked both paint orders and an absent active editor with a reference DOM. The focus cases include a dotted Unicode window ID. These are comparison cases for the Rust code, not a native accessibility session.
- The [wider editor run](vitest-editor-targets.config.ts) passed 964 tests in 48 files. The [renderer check](activation-types.cjs) reported no errors across 1,256 selected sources from 8,272 files. The [focused check](utility-owner-types.cjs) also passed for the four edited TypeScript sources. These selections overlap. The registry run warned about duplicate Three.js instances.
- [Tree-sitter](native-search-parse.cjs) parsed 29 Rust sources. The standalone harness now includes page focus and tutorial anchors. Its earlier queued snapshot does not contain every new case.

## Outstanding verification

The isolated page and tutorial geometry run subsequently passed. See the [window controls report](window-controls.md) for the later checks and remaining jobs. The linked run targets search confirmation. It does not cover the new pointer replay, utility wire format or tutorial cases. The linked renderer and native interaction tests have no passing result yet. Native keyboard interaction, simultaneous bottom overlays, complete editor coverage and cross-platform checks remain open. See [utility overflow](utility-overflow.md) and [native navigation](native-navigation.md).
