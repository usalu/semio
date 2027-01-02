# Inherited SVG letter spacing

The SVG importer inherited font-relative `letter-spacing` as an unresolved string, then recomputed it against the child tspan font size. A `letter-spacing=1em` on 10-unit text therefore became 20 units inside a 20-unit tspan. Both Rust and TypeScript now resolve letter spacing when computing each element style, before inheritance. `normal` resolves to the model default; negative and absolute values remain supported.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/📝️spacing.json` covers inherited and locally declared em spacing, negative inherited values, absolute values, and normal. Both native and TypeScript tests read it. The TypeScript test checks actual imported typography and compares Sharp-rendered explicit equivalent text. Red: 20270101T104306335Z-38662-q8v0ee. Five-case green: 20270101T104323004Z-40733-2liioy. Full importer suite: 125 passed, 0 failed, 20270101T104355861Z-43933-w6k45v. Chrome independently verified all five computed spacing values: 20270101T104349231Z-43362-b8nllu. Scoped repo limits reported zero over-limit rows, using its reported promotion-in-flight snapshot.

Sharp/librsvg recalculates inherited `1em` against the child size in this example, unlike Chrome computed CSS (probe 20270101T104231872Z-35268-2y2iqt). It was therefore used to render the explicit numeric equivalent, not as the inheritance oracle. Existing `ex` resolution remains a half-font-size approximation. Native test `svg_tspan_inherits_shared_computed_letter_spacing` was added but not executed due to shared native build capacity.

Production source paths: SVG importer `📄️document/🦀️.rs`, `📄️document/🟦️.ts`. Test paths: `📄️document/🧪️tests/🔬️unit/🦀️.rs`, `📄️document/🧪️tests/🔬️unit/🟦️.ts`, and the shared fixture above.
