# Gallery catalogue polish and composition coverage

The immutable `y` cut has two catalogue sections: 11 primitives and eight examples. The examples have EN/DE names and eight distinct 16×16 PNG thumbnail assets; each encoded thumbnail is 422 bytes, below the 512-byte UI text limit. The site descriptor names House as its example, while the editor's default snapshot constructor builds the concrete forest; which appears on a particular launch depends on the boot route and saved state. Source checks alone do not prove the initial pixels or localized candidate UI.

The `y` catalogue source supplies raw internal example IDs as row descriptions. The shared interpreter forwards the description; the actual TreeItem renders it as visible secondary text, `aria-describedby`, and part of the hover title. A direct React render confirmed that a German label `Waldpavillon` displayed `forest-pavilion`. Primitive rows also supplied raw kind IDs.

Live source now supplies short authored English and German descriptions for all eight examples and omits the primitive description when no authored copy exists. The following live paths changed, relative to `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/`:

- `📚️examples/🧱️gallery/🔣️descriptions.json`
- `📚️examples/🧱️gallery/🧬️descriptions.schema.json`
- `📚️examples/🧱️gallery/🦀️.rs`
- `📚️examples/🧱️gallery/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/📌️panels/🛍️catalogue/🦀️.rs`

The schema and all 16 localized descriptions passed an independent Ajv and actual React TreeItem rendering check in `gallery-descriptions-check.ts`. A focused Rust test checks that the registered labels and descriptions have matching coverage and no blank cells; it has not been run while the release builds. The immutable `y` input was not altered, so it retains the raw-ID presentation until a later authenticated build. A browser check in both languages remains necessary.

All eight registered examples can be inserted as a single named root group. In authored compositions, Forest Pavilion places Tree three times and Painted Crates once. Market Square places House, Car, Character, Tree, Painted Crates and Hexagonal Cut Concrete Forest Left once each. Forest Pavilion and Market Square are themselves insertable, but neither is placed inside another authored scene. The six remaining examples all appear as authored placements.


The existing `catalogue-preview-images` browser journey now compares each actual visible `tree-description` with the independent localized description fixture, requires fixture and preview IDs to match, and checks that the cube primitive has no description containing its internal kind. Existing image assertions remain. Journey registry loading (`--list`) passed without launching a browser; the independent Ajv and React `TreeItem` rendering check passed for all eight examples in both languages. The packaged browser assertion itself has not yet run.
