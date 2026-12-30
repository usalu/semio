# Full editor completion history trace

The full React canvas completion handler in `✏️TextEditor/🔤️completions-rename-and-menu/🟦️.ts:131` selects the identifier prefix and calls the Wasm session replacement, then `emitSelection()`. That method calls `deliver()` in `👥️session-presence-and-caret/🟦️.ts:70`; completion is therefore not simply missing from delivery. Rust `EditorHost::replace_selection` has no history owner.

The full React surface tracks explicit-draft undo in `🧰️surface-state-and-delivery/🟦️.ts` and otherwise delivers edits/splices to the action owner through an asynchronous outbox and a typing-run history grouping. The keyboard handler in `✏️TextEditor/🟦️.tsx:318` first attempts explicit-draft history, then dispatches undo. The exact deployed path and the ordering of pending completion delivery versus the undo transaction still need a production-owner regression before selecting a correction. No stage or source edit was made.

The settled deployed-browser rerun `20261229T150244255Z-68757-dpy60u` passed completion, Undo and Redo with focus retained; the original immediate-read observation was an intermediate render, not a confirmed product defect. No undo repair is warranted from that observation.
