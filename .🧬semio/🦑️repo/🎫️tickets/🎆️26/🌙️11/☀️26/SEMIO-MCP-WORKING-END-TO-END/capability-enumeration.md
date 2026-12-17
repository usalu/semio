# Capability Enumeration

Blank and whitespace-only capability searches enumerate the filtered catalog in capability ID order with zero scores. Nonblank queries retain BM25 and stopword-only queries return no hits. Search cursors bind the catalog content hash, query, and structural filters, and reject changes; page size can change. Other list tools retain their shared offset cursor.

The Rust pagination test checks the full fixture catalog; a shared JSON fixture checks blank classification against the independent Ajv JSON Schema validator. Node with Ajv passed all three fixture cases. Fleet test requests did not return during this work; Bun was unavailable on PATH. The Rust suite also checks a kind-filtered enumeration.

Rust tests exercise changed query, each filter, catalog replacement, and page-size changes. Native Rust verification is pending.
