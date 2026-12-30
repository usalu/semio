# Release admission diagnostics follow-up

The existing Warden wrapper-retirement check compares the observed process birth value to an exact positive admitted millisecond timestamp. The Darwin, Linux and Windows reader also returns a literal `gone`. The current declaration omits this valid value, causing a standalone TypeScript diagnostic. At runtime a gone process fails the exact equality, so that mismatch does not itself release a wrapper or explain a native build delay.

The compiler's optional free-memory observation has a distinct runtime issue. A present host whose availability is unknown produces JavaScript `NaN` when the caller subtracts the floor and reserve. That prevents the intended unknown-room branch from applying the already configured overhead retry timing. An explicit undefined check preserves the existing policy and does not admit a compiler or change a floor. A runtime change remains outside the active source preparation and is not included in this release attempt.

The pinned Pages path continues to use its managed native compiler and Vite artifact publisher. The independent local Vite service and optional optimizer corrections were staged by their owner and are under BACKEND-FIX-PREPARATION-DEC29.md.
