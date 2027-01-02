# Inherited SVG XML whitespace

The SVG 1.1 importer consulted `xml:space` only on the `<text>` element, so text beneath an ancestor SVG or group with `xml:space=preserve` lost leading, repeated and trailing spaces. Both Rust and TypeScript now walk the bounded ancestor chain to the nearest explicit `preserve` or `default`; whitespace-only text is retained in preserve mode. Explicit descendant `default` overrides ancestor preserve.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/📝️space.json` covers SVG and group inheritance, nested default override, and preserved whitespace-only text; Rust and TypeScript tests consume it. The TypeScript test compares source raster with a text-local equivalent through Sharp/librsvg. Red: 20270101T101004761Z-13163-k8maxr. Targeted green: 20270101T101025934Z-39931-3bm6h7. Full importer suite: 121 passed, 0 failed, 20270101T101045738Z-67419-kiyi2j. Scoped repo limits report zero over-limit rows.

Chrome on this host does not inherit XML whitespace from the outer SVG in the same example, while Sharp/librsvg does (20270101T100906612Z-43339-xbq10n and 20270101T100914714Z-52582-mr5g9q); this change follows the supported SVG 1.1 XML semantics, and the renderer divergence is explicit. Mixed `xml:space` changes within an individual text/tspan run and instance-specific `<use>` inheritance remain outside this repair. Native test `svg_text_inherits_shared_xml_whitespace_mode` was added but not executed due to shared native build capacity.

Production source paths: SVG importer `📄️document/🦀️.rs`, `📄️document/🟦️.ts`. Test paths: `📄️document/🧪️tests/🔬️unit/🦀️.rs`, `📄️document/🧪️tests/🔬️unit/🟦️.ts`, and the shared fixture above.
