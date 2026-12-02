# XLSX Remove Cell Path Reference

The language-neutral JSON cases provide original, removed, and expected surviving physical XML paths for dropping a row, removing a same-row cell amid foreign elements and text, and reanchoring an implicit follower. They include unaffected rows and expected exact inverse paths.

`xlsx-remove-cell-reference.mjs` builds an in-memory OPC ZIP with fflate, reads the worksheet back, and uses jsdom's XML DOM and serializer as an independent preserve-order reference. It checks all expected paths, a general single-removal path translation, the follower's temporary coordinate, restoration of its absent attribute, and equality of serialized DOM before and after the inverse. All three cases passed through `repo capacity run --memory=512 --cpu=1 -- repo tools exec bun`.

The cases are synthetic, use a foreign marker namespace for identification, and do not establish Excel acceptance or exercise the production RemoveCell operation. XML serialization is compared after parsing on both sides; original source bytes may be normalized by the parser and serializer. These fixtures need to be consumed by production integration tests to establish implementation parity.
