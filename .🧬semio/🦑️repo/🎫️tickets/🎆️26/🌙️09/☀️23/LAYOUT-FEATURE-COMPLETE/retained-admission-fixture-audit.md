# Retained admission fixture audit

The intended neutral fixture is 🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-text-renderer/🔣️retained-admission.json. It is absent from the live tree and all managed cuts under /Users/ueli/.l/3f08/c; the three cuts containing the renderer test directory contain only its Rust source. A filename and markdown reference search across tickets found no authored equivalent.

Three tests depend on it: the text renderer test, the number-stepper/chrome paint test, and the card-stack paint test. Together they require page (two integer atlas dimensions), size (number), and strings first, refused, and next. Their semantic contract requires the first glyph to be admitted, the refused glyph and certain chrome/card measurements to fail without changing previously accepted pixels or draw output, and a subsequent allowed glyph to remain admissible. Those behavioral constraints do not determine exact fixture values.

The card-stack source additionally spells variation selectors as backslash-uFE0F in the Rust string; Rust Unicode escapes require braces. Correcting that path alone cannot restore the missing fixture. No production or test source was changed; fixture recovery remains pending coordinator direction.
