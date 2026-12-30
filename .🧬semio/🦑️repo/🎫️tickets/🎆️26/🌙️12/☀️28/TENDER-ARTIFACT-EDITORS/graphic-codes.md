# Source position codes for embedded graphics

`gaebMedia(root, onFile?)` and `onormMedia(root, onFile?)` now include optional `codes: string[]` on media entries. Existing image bytes, names, context strings and source-node callbacks keep their behavior. The array contains each verified item code once, in source position order. The display context still uses its existing cap independently.

GAEB LV and ONLV media use the existing tender decoders’ node observers. This preserves significant GAEB numbering whitespace and index components and ÖNORM split and multi-use suffixes. The extractors require an unambiguous decoded item code. A media file referenced solely from a group, remark, cover or text-only ONLV position has no machine-readable position codes. A file with both item and group links keeps the item codes. A document which cannot be decoded into a valid Tender still exposes its existing media and context, with the position codes omitted. Duplicate decoded codes are omitted.

X31 does not decode as a Tender document. Its media codes come from exact `#Bild` references in valid quantity-row containers and the source’s `BoQCtgy` and `Item` numbering, including an explicit index. Unreferenced catalog files and ambiguous or missing quantity position codes are omitted. The target Tender must match these codes exactly for bulk assignment.

The neutral fixture `formats/tests/graphic-codes.json` covers an indexed and space-sensitive GAEB code, nine X31 references, and shared ONLV links across both free and split positions. Four new tests and 24 existing media and graphic tests passed. Strict TypeScript passed. `verify-graphic-codes.py` independently reads the native XML with Python’s XML DOM and verifies the same codes for annotated, shared and split source cases.
