# Late Draw text editor ownership

If a person typed while waiting for the text editor, then moved to another pane before it arrived, the arriving overlay stole focus and silently took the retained buffer. The mounted regression reproduced both effects.

The type-ahead handoff now checks whether it still owns focus before the editor focuses or consumes text. If ownership was left, the text remains available to copy or discard with localized late-arrival guidance. An empty abandoned buffer stays hidden; returning to the buffer before arrival re-establishes the handoff.

Validation: type-ahead and text-overlay mounted suites passed 29/29. Neutral fixture cases cover pointer and keyboard departure, an empty buffer and explicit return; SQLite independently checks retained text. These are DOM-mounted tests, not a live browser/device test.
