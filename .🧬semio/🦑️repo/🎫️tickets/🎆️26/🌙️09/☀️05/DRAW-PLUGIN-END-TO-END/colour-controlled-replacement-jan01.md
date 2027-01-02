# Colour picker controlled replacement

The mounted colour picker accepted unfinished text from an old controlled value after its owner changed. Opening red, typing green, replacing the controlled colour with blue and blurring emitted green against the new value. The mounted red test is 20270101T112803729Z-30842-kbulcb. Text drafts now bind to their originating control ID and controlled value. A replacement discards stale text and error state; an unrelated same-owner rerender still permits normal commit.

The host selection trace shows a separate same-ID, same-value Draw target replacement is already protected: Draw binds the exact selected layer IDs in each field action. InputView keys the colour subtree by those bindings, so a change of target unmounts the old picker; its continuous lane is also scoped to the bindings. The actual mounted InputView regression with identical red on two distinct layer IDs passed in 20270101T113301882Z-63694-i8ch8v. This is a jsdom host fixture, not a signed editor journey.

A held pointer gesture had the corresponding controlled-value bug: after pointer-down, replacing red with blue and releasing still committed a gesture into the updated value. Red receipt 20270101T113325563Z-66412-nd791s. The picker now rejects releases from a changed ID or a foreign controlled value, aborts the held gesture once, and allows the host to echo the most recently emitted preview. An older non-latest preview echo can be indistinguishable from an external replacement without an explicit gesture token and is conservatively cancelled; no guarantee is claimed for arbitrary delayed echoes.

The final mounted suite passed 12 tests in 20270101T113539447Z-84009-bufsd6. Neutral draft and gesture cases matched SQLite in 20270101T113539444Z-84010-5uka5h. Existing picker and popover suites passed 10 tests in 20270101T113509569Z-80312-dg0pvn. The release frontend must be produced against the updated ColourPicker source.

## Delayed preview echoes

The actual InputView continuous lane serializes one live delivery and coalesces later live offers. A mounted InputView fixture held the first delivery, issued 160 pointer moves, published the first delivery late, and then released. Matching only the newest local preview incorrectly aborted that gesture (red 20270101T113700474Z-92407-2bq82t). Permitting the echo but following it into the displayed session also rewound the slider to 20 instead of the latest 59 (red 20270101T113854714Z-5112-f6krnb).

The picker now records up to 128 distinct recent preview values plus the first value under the same gesture ID and initial source, accepts exact matching host echoes, and retains the local live session during those echoes. Draw emits canonical lowercase hexadecimal RGB. A different value cancels the gesture once. The mounted InputView delayed-echo test, including 160 moves, passed in 20270101T113908443Z-6705-2gba9n; component replacement tests passed 12 in 20270101T113908442Z-6703-dk6if9 and existing picker/popover tests passed 10 in 20270101T113908444Z-6704-13dao9.

History is bounded. An echo older than the retained history other than the first cancels rather than committing a stale gesture. A foreign update equal to a recorded preview cannot be distinguished from an echo without a host-provided gesture identity. No physical-device or signed-release browser journey was run.
