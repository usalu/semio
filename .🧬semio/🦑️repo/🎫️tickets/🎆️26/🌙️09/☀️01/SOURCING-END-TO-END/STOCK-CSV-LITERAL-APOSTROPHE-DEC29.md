# Literal apostrophes in Stock CSV

The exporter protected formula-like text with an initial apostrophe, and the importer removed that prefix. An actual source name such as `'=1` was exported as-is and then changed to `=1` on import. The common escape alphabet now also reserves an initial apostrophe. Export adds one prefix and every import decoder removes that single prefix. The eager writer, incremental stock cell writers and borrowed importer share the same alphabet.

The seven language-neutral cases exercise ordinary text, a formula-like string, one and several literal apostrophes, Unicode with a CSV separator, an apostrophe-only cell and interior punctuation. The independent d3-dsv framing and Lodash prefix oracle found four mismatches before the change and none afterward. The actual Rust one-byte writer, piece writer and borrowed decoder law has been authored and remains unrun while the native build lane is occupied.
