# SVG text and optional-content visibility

The SVG page graphics honored the PDF's default optional-content state, but the selectable text overlay used the unrestricted plain-text traversal. A downloaded SVG could therefore contain invisible searchable text from a group the PDF showed as off. The SVG overlay now checks the same `Layers::hidden_operators` and `Layers::hides` calls used by painting. It checks each form's own program inside recursion and evaluates the Form XObject's optional-content reference before descending. It uses the same default state as the SVG graphics. Plain Text deliberately preserves the existing unrestricted extraction.

The synthetic source uses a visible word, hidden marked text, a visible group, a visible Form with nested hidden marked text, and a hidden Form XObject. pypdf independently reads all six source words and MuPDF reads the three visible defaults. In the exact old SVG overlay extraction all six words entered its SVG text nodes (run `20261228T160038244Z-84290-xrozy3`). Focused native and pinned WASI metadata passed after applying the mounted selection and recursive visibility functions. Python parsed the actual generated SVG text nodes and matched the MuPDF visible words exactly, and plain Text matched all pypdf words (run `20261228T160112801Z-87747-x9l228`). The native harness substitutes decoded page/form objects and viewport positions while extracting the live traversal and visibility checks. A real linked decode/export/Save and browser still await a fresh artifact.

This correction concerns authored PDF optional-content layers in SVG export, including printing's SVG generation. The separate exact-seal acceptance is staged in [SVG-LAYERS-SEALED.md](SVG-LAYERS-SEALED.md).

## Repository unit fixture

The existing carry/export JSON now includes a 1,748-byte PDF authored with pypdf and independently checked with MuPDF. Its SHA-256 is 0898918769ebf169ed7b0ce35a0abed003b30d902501f5afe622d3055d5df51f. The native regression decodes those bytes through the real PDF decoder, checks all six words in plain text and exactly the three visible words in the SVG text nodes. The fixture identity and unit-source syntax passed in 20261228T161140138Z-51119-w211s8. The linked unit and browser runs require the fresh build.

After plain-text formatting moved into a shared fragment iterator, the mounted-source privacy harness was updated to include that exact helper. It again independently confirms visible-only SVG words and all six words in raw text, run 20261228T163152584Z-76499-khvorv.
