# Slice clock: host time for volatile functions (2026-12-22)

Stage: `Z/clock` (copies from `Z/formulas` where that stage holds the file). Nothing Rust was compiled.

## The hook

`ViewModel.host_clock` (TS `hostClock`): `{ localDateTime: "YYYY-MM-DDTHH:MM:SS.sss±HH:MM", entropy: 16 hex }`. It extends the view context, which already carries locale and session identity to every command. No second channel.

- Browser: `🧾️app-channel/🕰️host-clock` stamps the view of each command (`📥️invocation-frames` for React, `🔌️plugin-handle` for wgpu web). Renders are not stamped.
- Native: `wasm-program-exchange/🕰️host-clock` (`localtime_r` on Unix, `SystemTimeToTzSpecificLocalTime` on Windows, `std` `RandomState` for entropy) stamps `handle_action` and `handle_command`.
- Guest: reads no clock. `XlsxHostContext::of(view)` → `XlsxCalculationEnvironment::of_reading`. The bounded native edit lane gets the view through the new `native_edit_mutations_in_view` (macro arm `in_view:`).
- Recorded values: the mutations carry computed caches, so replay, undo and other copies never ask for a clock.
- `Recalculate { local_time, .. }` lost `local_time` (the unsent `localTime` argument is gone).

## Behaviour

| When | Volatile cells |
|---|---|
| F9 | refreshed, random values redrawn |
| Grid cell entry, array formula create and edit (all three subsets) | refreshed in the same gesture, one undo step |
| `=TODAY()`, `=NOW()`, `=RAND()`, `=RANDARRAY()` typed in the grid | value at once |
| No clock | stored values kept, nothing dated; en/de notice; `=RANDARRAY()` is not entered, only the notice |
| Viewer, undo, replay, sync | stored values |

**Open (decision).** Opening creates no edit: no dirty mark, no undo step, no write that two copies could fight over. **Refresh on open is therefore not built**: until the first edit or F9 the stored values show. Showing fresh values on open needs an ephemeral overlay: a host-dispatched open action, an XLSX transient holding `(base revision, volatile values)`, and the grid renderer reading it (grid lane). There is no document-open hook in the manifest today.

## Gaps

- Refresh on open (above).
- Paste, cut and details-pane (snapshot) edits have no view context: they keep the stored volatile values; a volatile formula entered that way has no value until the next grid edit or F9.
- Headless and agent (MCP) hosts stamp no clock: they get the no-clock behaviour.
- `=TODAY()` / `=NOW()` do not get a date number format by themselves (number-format lane).
- Every recalculating edit of a volatile workbook writes the changed volatile caches; a workbook with very many of them can exceed the one-gesture publication rows. Not measured.
- In a clockless host the notice repeats on every recalculating edit of a volatile workbook.

## Verification

- Ran: `repo tools exec --light bun -- test` on `app-channel/🕰️host-clock/🧪️tests` (11 pass; expected strings from Python `datetime`/`zoneinfo`: UTC/local date boundary both ways, DST spring and autumn, half-hour and negative offsets). Changed TS files transpile.
- Ran: `rustfmt` parsed the changed Rust files (only missing-module errors from the partial stage).
- Not run: every Rust target; TypeScript type check; live browser and native shells; the Windows and Linux clock calls.

## Targets

- Cargo: `semio-s-artifact-stdio-xlsx-base-calculation --test formula_semantics_laws`; `semio-s-artifact-stdio-xlsx-base --lib` (`host_clock_laws`), `--test editor_laws`, `--test mounted_store`; `semio-s-artifact-stdio-xlsx-base-mutations --test formula_mutation_laws --test array_mutation_laws --test mutation_laws`; `semio-s-artifact-stdio-xlsx-strict`; `semio-s-artifact-stdio-xlsx-transitional`; `semio-s-artifact-stdio-contract`; `semio-framework-manifest-view-model` (`view_context_capacity`); `semio-plugin` (check); `semio-renderer-wgpu-program-exchange --lib` (`host_clock`).
- TypeScript: `🧰️framework/🔨️modules/🧾️app-channel/🕰️host-clock/🧪️tests/🟦️.test.ts`; `📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-extension-dispatch/🟦️.ts`; `…/🧪️tests/📯️typed-operation-completion/🟦️.tsx`; type check of `@semio-tech/framework` and the renderer engine.
