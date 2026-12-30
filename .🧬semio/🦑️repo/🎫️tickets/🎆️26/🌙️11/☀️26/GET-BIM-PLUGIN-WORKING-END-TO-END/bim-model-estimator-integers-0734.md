# Safe integer model estimate

- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📦️model-cache/🧊️estimate/🟦️.ts: 40cbf0411a34a88ed2b6a178d28257f6353fa5d5c101e80600d1bf8c8c2ab1cd
- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🧊️estimate/🟦️.test.ts: 956cab2c178f88c8ff0cc9f013ded7cee535c45d6be93f64b7a41e91c50db088
- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🧊️estimate/🔣️.json: 9a6868e679b5cd5d08196b8de81df31e2da6f13f462231aeefdac055b13fe731
- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🧊️estimate/🔣️.schema.json: 81489c3e5c654b5855ae609d45fb6941826e9eb6211448c5aa6fc7be9d99df3b

Finite positive texture dimensions are rounded up independently before estimating RGBA pixels. Each resource total remains a safe integer; invalid or out-of-budget sizes return the limit-plus-one sentinel. The existing estimate still describes counted Three.js resources, not total JS or GPU memory.

Seven focused Bun tests passed (20261230T073429694Z-21440-fcf8on), source TypeScript check passed (20261230T073429695Z-21444-4n30dr), and AJV schema validation passed (20261230T073429692Z-21448-79r0oq). The fractional case is independently checked with SQLite.
