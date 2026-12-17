# Generation 2D Text Preview Receiver

The Draw extension owns the original scene. Its native text transfer retains the indexed store and epoch, copies the source String through the retained cursor, and returns typed text, affine geometry and supported style. An evaluated `draw.drawing` record identifies a Text drawing by its existing kind and content handle. The editor cannot resolve that handle through its own component-local DrawingStore.

Generation 3D uses the existing invocation registry to send `tessellate` to the BRep actor and bind the reply to its originating preview window. The analogous Generation 2D entry points are `evaluate_tick_with_seeds` and the retained preview resolve route. Request Text only for the authoritative evaluation of an open Edit or Generate preview, through the same mounted Draw extension that produced the handle.

The pending read must own the invocation and bind the window, Store generation, document revision and drawing content key. The reply must match that pending invocation and still agree with its window's current evaluation. The Draw reply also carries its own owner and exact store epoch. Drop or retire results for superseded edits, example changes, unloaded windows or replaced actors. Leaving a window should cancel any work still owed through the original extension owner.

Build text layers using the existing node-to-layer conversion. Carry the original UTF-8 string, catalog family ID, anchor, size and six affine coordinates. A completed scene reply should invalidate only the owning preview window and remain ephemeral. The rectangle can continue to render from its already authenticated evaluation projection.

A standalone native Text test should prove paid source admission, page-by-page copy, exact handle and epoch, cancellation and close. A mounted browser case should exercise a Text node, select a supported family and verify actual drawn content and affine placement in both UI locales. Live Edit and Generate receive handling and the browser proof are outstanding.

## Recipient source written on December 16

`🧵️preview-eval/📝️text/🦀️.rs` creates `readText` and `readTextCancel` calls to the Draw actor. The reply classifier borrows the original output, checks all six exact request fields, distinguishes success from a cancellation acknowledgement, and validates the producer owner and epoch as canonical unsigned decimal values. Its native witness uses the same eleven-case JSON matrix as the independently passing XState test.

`🚪️io/📝️text/📸️snapshot/🦀️.rs` projects accepted UTF-8 text and the font catalog ID into the existing canvas baseline convention. It carries the exact six affine values, opacity, solid fill and stroke. Scene composition requests a reply only for a Draw Text handle in the current evaluation and uses it at the drawing’s original stable position and ID. The native witness checks this selection before asserting geometry and authored text.

The application’s command recipient and source scheduler still need to connect these features. The framework’s render view exposes an exact per-call window ID for the eventual accepted-body lookup. The live document publication keeps a typed immutable channel lease; nearby SVG code shows the acquisition and close turns. A text request may use a decimal operation token on the wire and must retain the full original revision digest and source generation on the application side.
