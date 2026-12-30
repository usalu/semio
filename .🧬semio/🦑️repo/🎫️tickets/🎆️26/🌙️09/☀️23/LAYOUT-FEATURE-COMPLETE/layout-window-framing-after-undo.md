# Layout framing after Undo or reopen

The Page control and canvas already fall back to the first surviving page when their explicitly saved page ID disappears. The camera previously accepted the removed page’s saved fit, so the surviving page could be displayed with the old page’s crop or orientation. This could occur after Undo removed a newly created page, or after the window reopened with a page ID that the current document no longer contained.

Blueprint and Preview now fit the page they display when the saved page is missing. A valid saved page retains its explicit fit. An addressed Zoom to Page or Zoom to Selection records its new framing against the page the window actually displays, including after recovery. These changes use the existing window config and keep the sibling window’s state independent.

The [language-neutral fixture](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔭️zoom/🧪️tests/🔬️unit/recover.json) covers a surviving saved page, implicit default, removed saved page and empty projection. SQLite independently checked the restored bounds in run `20261227T081938323Z-68304-rlvbwm`. The repository-pinned Rust parser accepted all four changed Rust files in run `20261227T081938039Z-68305-i6kxs4`.

The native reserved-Undo test creates and fits a wide Preview page, removes it through Undo, checks the first surviving page’s fallback fit, then requests a fresh fit and verifies the Blueprint camera remains independent. Native and Chromium checks remain pending. The frozen POC and shared renderer were untouched.
