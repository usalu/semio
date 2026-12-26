# 👓️ Second reading of the uncompiled changes, 25.12.

Tree: `~/.frz/ccy`. **No Rust was compiled or run. No vitest, no type check, no browser.**

## Defects found and fixed

### A. Number fields

| Defect | Effect | Fix |
| --- | --- | --- |
| wgpu continuous number `Input` and `NumberStepper` applied a German point while it was typed | `1.0` applied on the way to the refused `1.000` | `number_text_settles` (locale) and `edit_waits` (commit rules): held until Enter or blur, with a one-shot press when none is open |
| wgpu accessibility value of an immediate-kit number input | the same, per DOM `input` event | the text waits |
| wgpu dialog number and axis fields showed no refusal, and Confirm stayed live | a refused draft could be submitted with a default | refusal line under the field and as its description; Confirm and choices gated (`ChromeDialogRequest::refusal`) |
| Program values from a range input (`1.125`) read as German | refused as ambiguous (retained slider and dialog slider) | a program number is taken as one |
| `conformance-corpus` expected `Err("")` for `x` | law would fail (`“x”` without a language) | expectation updated |
| React continuous number `Input` offered the same value again at Enter and again at blur | an extra press after Enter | only a held or unreadable text is offered again |
| Tests still expecting `textbox`, `type="number"` or old engine keys: operator inputs, theme alpha, browser keyboard scope | would fail | updated; operator inputs now mount in German |
| CAD renderer story used `<Input type="number">`, which the type no longer allows | type error | `NumberInput` |

New laws: `a_german_point_waits_for_enter_or_blur` (`🧪️scrub-press`); the Rust field law now also reads the `settles` rows.

No mangled or doubled replacement was found in the listed files.

### B. Placement, second round

No compile or behaviour defect found by reading (cursor against `WorldToolPickCursor`, authority arm and all `WorldInteractionActive` matches, host sync, host test imports and manifest, select grip and its tests, play-app flag, React hit test).

## Checks run

- Node law of the field 6/6, of the reader 11/11.
- `rustfmt` parse of every changed `.rs` of both changes, TypeScript parse (no types) of every changed `.ts`/`.tsx`: no errors.
- `lock-strict-1224.py` on `.`, `✏️s`, `🌎️hub`, the BIM model workspace and `🧰️framework`: 0 missing, 0 undeclared.
- Crate sizes: 359 BIM crates, the touched framework crates and the wgpu shell crates, all under 262144 bytes. Nearest: `semio-os-infinite-world-interaction` 255644, the retained `🍃️nodes` crate 247364.

## Not run

Every Rust build and test, all vitest suites (including the tests I updated or added), type check, browser. The TypeScript surface-pick law was not rerun (its files are unchanged since its last run).

## Doubtful

- wgpu: Escape on a continuous number field does not drop a held text; the next blur applies it (Escape only reverts blur-committed fields).
- wgpu immediate-kit inputs reached only through assistive technology: a German point form (`1.5`) is now not applied at all without Enter on the canvas.
- wgpu `stepper_metas` path (dead per the first reader), operation reveal delay and `staged_number` still parse dot-decimal only.
- Without a language, `1.0` still applies on the way to the unread `1.000` (the shared law says so, React and wgpu alike).
- A refused dialog field also gates choices that would not read it; Cancel stays open.
- The wgpu mirror strips a trailing non-number word from a spinbutton's text, which also hits a draft such as `12 x`.
- Surface pick restarts whenever the interaction revision moves; on a large, busy scene a hover may lag. Cost unmeasured in both hosts.
- TypeScript types were checked by eye only.

## Is the reading complete?

A: every changed hunk of the listed framework files (against `ccy-numbers`) and the new files were read; `Cargo.lock` only through `lock-strict`. Differences there that belong to the choices and undo patches were not reviewed. B: the second-round files and hunks were read; other BIM differences between `ccy` and `ccx`, and the first round, were not.

## Files I changed (`ccy` only)

- `🧰️framework/🔨️modules/🖱️ui/`: `🌐️locale/{🦀️.rs,🔢️number/🦀️.rs,🔢️number/🧪️tests/🦀️.rs}`, `🎯️targets/🧊️wgpu/⚡️events/{🦀️.rs,🧮️control-commit-rules,🧭️event-model-and-focus,✍️drag-scroll-and-edit-api,🖱️accessibility-and-pointer-dispatch}/🦀️.rs`, `🧪️tests/{🧪️scrub-press,🧪️conformance-corpus}/🦀️.rs`
- `…/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/`: `🎚️chrome-state/🗨️chrome-overlays-and-tour`, `🗨️view-overlays/💬️chrome-dialog-and-tooltips`, `🕹️input/💬️chrome-dialog-and-tooltips`, `🖐️pointer/🖱️pointer-input/♿️access-and-routing`
- Renderer: `🗣️Interpreter/✍️input-views/🟦️.tsx`, tests of `📌️ChromePanels`, `🕸️NodeGraph/🎛️operator-inputs`, `🧪️tests/⌨️browser-keyboard-scope`
- CAD `📖️stories/🎭️renderer/🧪️.story.tsx`
