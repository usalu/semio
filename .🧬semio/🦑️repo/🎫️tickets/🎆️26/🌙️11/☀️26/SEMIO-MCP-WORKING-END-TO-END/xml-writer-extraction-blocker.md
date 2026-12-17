# XML Writer Extraction Blocker

The XML snapshot Cargo manifest names `semio-s-artifact-stdio-xml-snapshot-writer` at `base/🚪️io/📝️text/📸️snapshot/🧵️writer/📦️packages/🦀️rust`, but that directory is absent. Its text snapshot source also declares the absent `🧵️escape/🦀️.rs` and absent `🧵️escape/🧪️tests/🧪️canonical.rs`. Both omissions occur in the same recently replicated extraction. The snapshot source references `XmlWriteCursor`, `XmlWriteTurn`, `xml_wrap_attribute`, `EscapeMode`, and `EscapeCursor`.

Read-only `git show HEAD` of the same snapshot source confirms that the committed version predates this extraction: it has a monolithic synchronous writer and escape functions, but no resumable writer cursor. A search of the XML and BIM trees found no implementation or use of the cursor beyond its new re-export. Replacing it with the older synchronous writer or creating an empty package would not preserve the new bounded writer contract. The original newly authored source or its owning replica is required to recover that implementation. The path dependency remains unresolved and Cargo metadata was not claimed to pass. No production source was changed.

## Active repair

After the missing authored files remained absent, the active parent restored the exact previously committed text and attribute escaping functions and 120-column wrapping predicate. The unresolved writer re-export, manifest dependency, nonexistent escape module/test references, and missing writer workspace member were removed. Other current parser and retained-document source was preserved. A source comparison confirmed the restored functions and predicate exactly match the prior source. Cargo metadata --no-deps for the actual XML snapshot manifest completed successfully.

The existing OOXML canonical fixture test requires the component test build and was not executed under the no-heavy-build instruction; its independent quick-xml comparison remains in place. The restored active writer is synchronous, as the preceding implementation was, and no new bounded cursor is claimed.

## Retained document follow-up

The later missing `📥️original-rows` production module and its missing test module had only declarations in the XML tree; the current retained document implementation differed from HEAD solely by that missing production module declaration. Both disconnected declarations were removed after checking the referenced files were still absent, returning the real retained implementation exactly to its prior contents. Targeted native metadata compilation of the actual `semio-s-artifact-stdio-xml-snapshot-document` crate against retained dependencies succeeded. This does not claim that the missing authored original-rows feature was delivered.
