# Matrix participant clearing

Optional matrix responses may contain a subset of row-to-choice associations. A participant could select a row but the matrix control offered no way to clear that row while retaining the other answers. The answering twins now support a clearRow edit with paramKey: it removes just that row, leaving the remaining values intact; an empty object is recognized by validation as unanswered. The actual setTryValue command accepts operation-only buttons and passes the row key through. The parent lane owns the localized renderer button.

The language-neutral answering fixture covers clearing a row from a partial response and clearing the final row; the TypeScript suite checks expected JSON with the independent JSON Patch implementation and the Rust suite reads the same fixture.

- Red: 20261226T181815504Z-40955-kd7scq.
- Green: 20261226T181841445Z-46373-wvadya (9 tests).
- Focused TypeScript check: 20261226T181908672Z-52294-vaoax0 passed.
- Rust fixture suite unrun because native builds were excluded.

Separately, matrix controls show at most 30 columns without search or paging. Parent lane owns the renderer repair.
