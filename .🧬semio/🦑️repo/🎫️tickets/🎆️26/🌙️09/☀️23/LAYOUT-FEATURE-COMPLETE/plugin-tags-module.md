# Plugin tag module

The new manifest root re-export lacked its TypeScript module. The Rust manifest method specifies exact tag matching and sorted, deduplicated IDs. The TypeScript implementation follows this contract and treats omitted optional tags as empty. It compares Unicode scalar values to match Rust string ordering.

A neutral JSON vector and independent SQLite binary-order oracle cover duplicates, case, prefix and supplementary Unicode order. Focused test passed in run 20261226T174909900Z-34071-fgkish; a direct manifest-root import passed in run 20261226T174917104Z-34494-p7tbr4.

Concurrent work supplied validPluginTags and its root export. Its initial string-array validation was less restrictive than the current PluginTags schema. Updated it to apply the schema item limit, string length and pattern, and uniqueness; kept tag selection unchanged. Tests now compare against the actual schema using Ajv, including boundary values, and the two tag suites pass (run 20261226T182444349Z-34077-dfb6l2). Both root exports resolve (run 20261226T182522307Z-35806-nwhl9o). The four unrelated duplicate keys reported by the registry sync remain present and were left unchanged.
