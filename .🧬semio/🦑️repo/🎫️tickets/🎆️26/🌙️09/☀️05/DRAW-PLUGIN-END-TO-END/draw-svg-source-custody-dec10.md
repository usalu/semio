# Draw SVG Source Custody — December 10

The ordinary retained command borrows a payload of up to 16,777,216 bytes, and currently calls SvgImportJob::new, which parses and binds in one turn. The XML cursor owns and indexes a contiguous String, so funding a one-shot source clone does not solve release of the complete advertised range. The successful browser mixed-window fixture had 768 shapes and 44,958 bytes. A neutral same-scale fixture is independently accepted by saxes.

The staged SvgSourceCopy reserves and copies a borrowed UTF-8 source under the original wallet, and can transfer the owned String into the actual staged SvgXmlInput. The four-test native reader run passed zero-grant ownership retention, a small Unicode copy and actual input cancellation before native lane p82566 was reclaimed. It is not a full-range solution.

The staged SvgPagedSourceCopy owns separately funded, UTF-8 aligned pages of at most 4096 bytes, with a paged list and partial-page cancellation retirement. SvgPagedSourceScan stores its own cursor and reborrows the original completed page owner on each turn, yielding at most 256 source bytes without splitting a scalar. It does not create self-references and can be stored beside the owner. Native tests using the real qf3ff80 framework wallet passed for all 16,777,216 bytes, including a scalar crossing a page boundary, original page copy and list admission, byte-for-byte funded scan, partial-page cancellation and retirement. Every observed release demand was at most 4096 bytes. Tests use one item, 32768 copy bytes, 32768 capacity bytes and 1048576 release bytes per turn; actual active application grant must still be verified.

Run the paged-source check with repo tools exec --light bun -- <ticket>/run-native-svg-paged-source.mjs and the independent oracle with draw-svg-source-oracle.mjs. The 16 MiB test is a custody/scan fixture, not an XML parser fixture.

The paged scan is not connected to XmlDocumentCursor: that cursor indexes contiguous slices and existing prolog, tag, entity, comment, text and declaration helpers expect contiguous input. A resumable cross-page lexer, paid token/string accumulation, paged XML children, funded SVG binding, Draw job construction/stepping, publication and full editor compilation are still necessary. The String allocation admission checks actual capacity after reservation; an allocator returning more than requested retains an error owner that needs a separately funded close, so its physical ceiling is not proven on every allocator. No live sources were modified.


## Paged XML lexical frontier

The guarded stage script stage-xml-paged-tag.mjs extracts the existing staged XmlTagCapture transition logic and emits paged-xml-cursor.rs with a scalar entry point on the actual capture type. The standalone reader drives the same extracted transitions from the paid paged source with one retained lookahead and funded item acknowledgement. A 4 KiB boundary fixture exercises a cross-page attribute and multibyte scalar; the resulting XML tag item ranges agree with saxes. The actual cursor overlay is not yet compiled with its entire XML crate or wired into document traversal.

The separate paged text reader scans one scalar per funded turn, retains a following opening delimiter, and incrementally decodes the tested named, decimal and hexadecimal entities. The test straddles the page boundary and matches saxes, including zero-effective-grant scalar acknowledgement retention. This is a staged lexical candidate, not an integrated XML node producer; the untested XML entity edge cases need comparison with the actual lexeme implementation before mounting.

The qf3ff80 runner passes four tests covering these two lexical cases, 16 MiB page scan, and partial-page retirement. Zero-effective-grant checks in this runner use AuthoringWallet::run. Earlier tests that used run_invoked with a zero grant only showed the particular tested denial and should not be treated as proof of a zero effective grant: run_invoked widens the effect for its reply handoff.


The text reader can now transfer its original cursor and retained opening delimiter to the existing start-tag capture under a separate grant. The test scans cross-page text and entities, verifies denied and admitted handoffs, then captures the following empty element with original absolute byte ranges. Both lexical stages remain ticket-only and are not yet connected to XML tree construction.


The full guarded paged-XML cursor source and actual XML document model were subsequently compiled and linked against qf3ff80. run-native-xml-paged-integration.mjs links the actual XmlTagCapture type from that cursor into the paged readers; all four native tests pass. The combined tests exercise both tag-to-text and text-to-tag paid ownership handoffs. The normal XmlDocumentCursor advance path still reads its contiguous String; this verification does not mean that ordinary XML traversal has been migrated.


The next guarded overlays add paged scalar turns to the actual XmlTagAccumulator and a separately identity-bound paged tag commit to the actual XmlDocumentCursor. The native integration test executes source page custody, the actual capture, paid range replay, the actual accumulator with a cross-page attribute and entity, and a self-closing root commit into the actual XML cursor. It checks true zero-grant retention and controlled cursor retirement; five tests pass. The independent saxes fixture agrees with retained attributes. The cursor candidate rejects its ordinary String advance while bound to pages. This does not yet implement document traversal, closing tags, paged children, long individual strings, parser error custody, binding or the Draw entrypoint.


## XML child-page migration check

The 768-sibling route cannot use the staged XML Vec growth policy: child_growth_demand rejects allocations over 32768 bytes. A ticket-only change of the actual XmlNode children field and its retirement carrier to PagedList was compiled against the native framework. It fails because PagedList lacks the RetainedEquality implementation required by the recursive XmlNode derive, and the XML retained clone producer explicitly constructs Vec children. The XML cursor and SVG binder still need corresponding producer and reader migrations. The candidate has not removed equality/clone behavior or changed live sources.

The restored qf3ff80 real XML/SVG chain reruns from its own guarded source stages via run-native-xml-paged-integration.mjs. Its five passing tests now include an actual paged-source-to-XML-document-to-SVG-binder-to-Draw-index self-closing root. Binder and Draw indexing remain eager and the multi-node parser and original 16 MiB String custody are unresolved.


The latest isolated runner rebuilds the exact staged XML cursor and actual SVG binder against qf3ff80 and uses the Draw index methods extracted from the guarded overlay. Five tests pass, and relevant invocation receipts are checked against the requested per-turn grant. The root and XML document handoffs now also have direct zero-grant refusal checks. The integration candidate is still partial and must not be mounted as a replacement for the ordinary route.
