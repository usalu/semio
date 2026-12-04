# Unicode Property Validation

The shared Rust JSON Schema validator now parses ECMAScript Unicode property escapes for the control category, `Extended_Pictographic`, and `Emoji_Modifier`. It accepts their registered aliases, including qualified general-category values, with positive and complement escapes inside and outside character classes. Invalid or unsupported names and property escapes used as range endpoints report a compilation error. This bounds support to the property families needed by the executable repository schema patterns. [ECMAScript character-class compilation](https://tc39.es/ecma262/multipage/text-processing.html#sec-runtime-semantics-compiletocharset)

The validator uses the standard Rust control-character predicate and ordered inclusive ranges derived from Unicode 17.0 for the two emoji properties. The range declarations carry attribution and refer to the repository copy of Unicode License V3. [Unicode 17.0 emoji data](https://www.unicode.org/Public/17.0.0/ucd/emoji/emoji-data.txt)

## Verification

- The first-party Rust validator and Ajv independently passed the shared JSON fixture. Its patterns cover the control category, complement, character-class negation, aliases, emoji properties, and invalid property escape syntax.
- For all 1,112,064 valid Unicode scalar values, Rust matched Bun’s ECMAScript regex engine for both emoji properties and Python’s Unicode category lookup for control characters. Each Rust complement was exact.
- The full optimized macOS CLI admitted live scheduler capacity requests by ID and by label in isolated store directories. [Scheduler Writer Authority](scheduler-writer-authority.md)
- The existing schema-pattern functional suite passed. Its TypeScript path performance assertion measured 6.95 ms against its 2.67 ms threshold on this host.
