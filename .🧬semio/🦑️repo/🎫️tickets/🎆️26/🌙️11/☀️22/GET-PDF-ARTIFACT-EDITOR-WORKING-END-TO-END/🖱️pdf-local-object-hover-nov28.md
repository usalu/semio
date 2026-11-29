# PDF object hover

The English Text layer and German Textebene now publish a pointer hover for each selectable row in the PDF object domain. The window binds hover and selection independently. Enter publishes the row’s object ID, the text layer displays the corresponding retained highlight, and leave clears the same pointer channel. The framework refresh is scoped to the text-layer body. Selection, Inspector, and PDF canvas repaint rules retain their existing routes.

The Content sweep points at the second text object in each language, checks that only that row receives the guest’s highlight and that the Inspector stays empty, then checks dismissal when the pointer leaves. The native text-layer fixture checks the bound object ID and style. The renderer suite covers pointer dispatch and clear through the retained button binding alongside the existing hover tests.

The five touched TypeScript files passed the focused repository typecheck. The complete retained interpreter suite passed 215 tests, including all four hover cases and the new button test. The newly compiled native descriptor names the Objects interaction domain on all ten PDF editor Text layer windows.

The updated PDF 1.7 editor component passed all 22 English and German selection and hover verdicts with the previously installed descriptor on the isolated host. Moving the real browser pointer onto `p0:t1` highlighted only that row in each language. The Inspector stayed empty, and moving the pointer away dismissed the highlight. The scenario tests hover and row selection immediately after Open, before the Text layer engagement pane covers the row. Canvas selection, clearing, Select All, both Shift-click modes, localized granularity refusal, and both console checks also passed. Select All produced 772, 398, 1,200, 990 and 640 outline pixels in the independently located object regions.

## Changed files

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf14/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🎬️actions/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/♿️text-layer/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧵️work/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️canvas/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🔤️display-views/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪟️tree-windows/🧬️window-data-and-granularity-picks/🟦️.tsx`
- `sweep-content.ts`
