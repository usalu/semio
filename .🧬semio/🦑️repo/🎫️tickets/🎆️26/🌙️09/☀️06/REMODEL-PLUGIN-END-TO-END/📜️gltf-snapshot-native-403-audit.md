# glTF snapshot native 403 audit

403 reports 26 errors in semio-s-artifact-stdio-gltf-model-snapshot-root. Three underlying contracts are missing, with repeated derive cascades:

- snapshot-root/🌐️retained-uri/🦀️.rs:73,155,230 refers to input_uri::PREFIX_TEXT. Its explicitly mounted 🚪️io/🧵️json-source/🌐️data-uri/🦀️.rs defines only private byte-slice PREFIX, not PREFIX_TEXT.
- The same consumer constructs ArtifactCanonicalJsonText::PrefixedOctets at lines 72,154,230. The owned framework pack JSON text enum 🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🔤️text/🦀️.rs provides Contiguous, Native and Octets, with bounded base64 cursor, but no prefixed variant. Correct repair must emit prefix plus base64 as one escaped JSON string across bounded page boundaries.
- RetainedBufferUriNode and BufferObjectUri derive RetireOwned around RetainedOwnedProjection at lines 129–131 and 168–170; the projection owner 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️projection/🦀️.rs exposes paid original alias close but no RetireOwned implementation. A generic derive cannot compile. Repair must integrate the actual original-bound controlled retirement and not discard or freely drop the projection.

405 captured source 273a2124b230. Its data-uri, pack text and retained projection files are byte-identical to current at inspection and lack the cited contracts. Its glTF retained-uri file contains all failing references and derives; current adds only unrelated matches_selection since that cut. Thus source mismatch is present in 405, although it has only been observed reaching source admission, not compiling this unit. No source was edited and no build was started by this audit.
