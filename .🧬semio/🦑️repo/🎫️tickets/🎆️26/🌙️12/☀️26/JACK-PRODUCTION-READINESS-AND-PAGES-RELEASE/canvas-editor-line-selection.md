# Canvas text editor line selection

The canvas editor uses UTF-8 byte coordinates, including its caret and selection range. The context menu had calculated line boundaries using JavaScript string lengths in UTF-16 code units and the last scene buffer. A line containing `é🍉` before `match x` starts the second line at byte 7. The old calculation treated it as starting at offset 4 and selected only part of the second line when the actual caret was at byte 7.

The existing canvas action now selects from the live session text. The implementation searches UTF-8 newline bytes and excludes the full CRLF delimiter where present. It keeps empty lines and clamps a caret beyond the current buffer. The fixture verifies exact byte ranges against Node Buffer in nine cases, including emoji and CJK. The green test is `20261229T205505173Z-99814-ws2028`, with 9 tests and 19 assertions, and the canvas entry point transpiled in `20261229T205505183Z-99815-54n1fi`. A rebuilt mounted Jack browser result is still pending.

## Source afterimages

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🟦️.tsx`
  `b84afd45c4921394bb87004c2e7cee6624c3e09b0558b0cf4c4f4458983c8091`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🖱️line-selection/🟦️.ts`
  `59704469bdd0b4934f41f8054bba4dd26837a048bdbd70c9e7f6ccd99ad44af9`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🧪️tests/🖱️line-selection/🔣️.json`
  `c5842a559d60ccf2d9d1f035b54e9ac48f2f4d35f8802858b83c4cc447c8e5a8`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🧪️tests/🖱️line-selection/🟦️.test.ts`
  `ae610d917a19ce113f07857ff9be70bcd678b4c95a361033fb9c6c71c78cd06a`
