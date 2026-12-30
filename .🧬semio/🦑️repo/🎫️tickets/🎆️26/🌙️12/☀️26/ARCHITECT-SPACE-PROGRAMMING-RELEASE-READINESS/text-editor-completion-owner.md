# Text editor completion owner

Restored `✏️TextEditor/🔤️completions-rename-and-menu/choices.tsx`, the missing imported React listbox. The list and option IDs match the editor input’s `aria-controls` and `aria-activedescendant`; the chosen option reflects the current selection, pointer activation forwards the original item and mouse down retains editor focus. The editor’s existing hook owns prefix replacement, rename preview/commit/cancel and context-menu state.

Ticket-local Vitest/JSDOM run `20261228T193123085Z-3906-i1b9zw` passed two tests covering the rendered choices and actual hook completion, rename and menu transitions. The test substitutes WASM session creation and uses a fake session; it does not prove browser rendering or the WASM editor integration. The initial run failed to resolve the missing owner before implementation (`20261228T192947121Z-99897-g18jl3`).
