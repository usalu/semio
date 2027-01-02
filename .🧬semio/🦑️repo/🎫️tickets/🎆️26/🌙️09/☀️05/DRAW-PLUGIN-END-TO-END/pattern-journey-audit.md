# Pattern journey audit

- `Interpreter/🔤️display-views/🟦️.tsx:123-125` renders the image itself with `data-ui-node-key`; the journey must select `img[data-ui-node-key="${previewKey}"]`, not only its descendants. Lines 132–142 show that retained content resolves asynchronously, so wait for `currentSrc` before decoding.
- `properties/🧱️pattern/🦀️.rs:14-24` makes a default-open image row and an apply tree item bound to `editFill`. `Tree/🍃️item/🟦️.tsx:244-246` exposes the tree item, and `Tree/⌨️roving/🟦️.ts:26-27,105-125` maps Enter to its click.
- `schema/🦀️.rs:321-333,355-360,490-520,534-543` serializes shape layers with flattened `attributes` and a `kind` tag. `🎨️paint/🦀️.rs:42-47,73-77` defines the camel-case `pattern` kind and its `asset`, `width`, and `height` fields. The journey's export assertion matches those fields.
- This was a source audit; no build or runtime test was run.
