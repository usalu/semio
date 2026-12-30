# SVG text and attribute escaping

PDF SVG export now streams escaped UTF-8 segments directly into its formatter. Text and attribute values escape ampersands, angle brackets, and double quotes. The formatter drops disallowed controls and U+FFFE/U+FFFF and preserves XML whitespace. It replaces the prior chain of whole-string allocations, including for large image data URLs passed through those attributes.

Five language-neutral vectors passed an independent Python SAX escaping and ElementTree round-trip oracle for both text and attributes. An exact native source test covers escaping and invalid scalar removal. The complete export source passed the pinned crate-root parser, and the extracted `Display` implementation passed pinned Rust checking with code generation disabled.

Full native execution and a browser download from the current sealed candidate remain pending. The working-source change makes no SVG export latency claim.
