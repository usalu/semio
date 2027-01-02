# Import refusal must not report a success warning

Both Draw natural-file SVG streams prepared `drawing.import.left-out` as soon as SVG decoding completed, before `take` and drawing-size admission could fail. The non-SVG document route did the same before replacement admission. The host asks the stream for its notice on either success or refusal, and promotes an available refusal notice to error severity. Consequently an oversized SVG with an unsupported feature could report that features were omitted instead of explaining that import was refused.

Both streams now hold the omission notice locally until the result mutations are successfully prepared. A failure leaves no success notice, so the host can report the actual refusal. The existing terminal `Done` state still prevents a failed stream from being resumed; no cancellation or retirement guarantees are claimed.

The shared neutral fixture `🚫️notice.json` covers a successful SVG with an unsupported foreign object and a size-rejected SVG with the same omission. Native test `streamed_svg_failure_does_not_publish_success_warning` drives both real streams, checks the exact size refusal, successful one-shot warning and terminal behavior. Chrome DOMParser independently confirmed the two fixture structures and rectangle counts (1 and 1024) in run `20270101T124417912Z-88787-saiv4l`; `svg-refusal-notice-oracle.mjs` is adjacent to this note. Chrome does not validate Draw-specific size or notice semantics.

Scoped `repo limits` reported zero near and zero over. Native test has not run due to constrained managed capacity; no competing native job was started.
