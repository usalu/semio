# Draw text navigation while layout updates

The text overlay used the last published UTF-16 offset to decide whether it could handle line navigation. A same-length replacement could move a line break without changing that offset. Home, End, and Shift+Home could then move the caret or selection against the previous layout.

Draw now checks that the published layout describes the value currently in the textarea. While it waits for the corresponding layout, the native field handles the navigation key and the overlay clears any remembered vertical column. When the matching layout arrives, Draw resumes navigating by its painted lines.

- Three mounted cases reproduced interception of the keys before the fix in `20261230T192913131Z-63445-j2r5d3`. They use a shared text fixture and an independent SQLite calculation of the updated line boundaries.
- All 31 mounted text-overlay tests passed in `20261230T192938408Z-91696-1a6c5m`, including IME, clipboard, and caret navigation. The three release source policy tests passed in `20261230T192938397Z-91697-3fm9z9`. The current text-overlay source is required in the Vite witness.

Both release producers, the stage, browser acceptance, and promotion were confirmed live in `20261230T193015179Z-30540-r6bgqc`. The production candidate is still pending. The Pages checkout still contains the preview.
