# Archive command ingress bound parity

CopyDocumentArchive (52) and InspectDocumentArchive (53) carry archives but were assigned the generic 8 MiB ingress ceiling. Their TypeScript page classifier and Rust original-command guard now share the existing 128 MiB plus 64 KiB document archive ceiling used by Load (32) and Merge (43). Generic commands retain the 8 MiB ceiling; protocol pins and archive decoding are unchanged.

The language-neutral archive ingress corpus includes both new tags at 8 MiB, 8 MiB plus one, the archive maximum, and one byte over. Its JSON Schema is checked by Ajv and expected limits are independently evaluated with SQLite; the focused TypeScript test also exercises the actual ingress page writer. The existing Rust unit consumes that same corpus.

The focused Bun run first failed at Copy 52 over 8 MiB (receipt 20261229T121405934Z-92217-1ohblg), then passed two tests and 48 assertions after the change (receipt 20261229T121436674Z-92968-h9fv2v). The Rust test was not run: native compilation was excluded while the shared release build was active. No download, browser, or native build was performed.
