# DDB Overlay Link Census

Streaming the held ddb `.snapshot.rows` found 323 link records. Of these, 315 have `node_modules` as a path component and fall under the existing dependency-binding skip. The other eight all have a `dist` or `📤️dist` component and an absolute target strictly below the original workspace Products root `.cache/b/p/m`: five WFC artifacts, Forms, DIN4108 `dist`, and DIN4108 `📤️dist/prototype`.

Under the proposed generated-Products-only removal rule, all eight non-node_modules records qualify and no other link records remain to classify as dangling or escaping. This census concerns the immutable snapshot inventory and lexical recorded targets; it does not prove a future copied overlay has no new links or that the proposed implementation is correct. The current materializer performs its snapshot proof before the later link settlement walk. Run `20261217T000650960Z-99176-n7mm8p` was read-only; no Hub or product change was made.
