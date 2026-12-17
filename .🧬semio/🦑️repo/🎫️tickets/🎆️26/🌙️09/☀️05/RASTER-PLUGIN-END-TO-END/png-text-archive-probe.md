# PNG Text Archive Probe

`png-text-reference.ts` builds a 32×32 asymmetric PNG with ordered tEXt Title=café, zTXt Comment=hello and iTXt Description=雪 chunks. Sharp independently decodes every RGBA pixel and system zlib validates the compressed value; generation passed run 20261213T183810624Z-21020-z01xqd. These checks do not prove Raster retained the metadata.

`png-text-archive-browser.ts` imports this fixture through the real picker, checks the full independently decoded image, exports a document archive, parses its outer archive structure with the public `decodeDocumentArchiveBytes`, reopens it in a fresh context and compares all exported pixels. Its syntax passed 20261213T183904421Z-21663-bmfqwg; no headed browser was started. It explicitly reports `metadataVerified:false` and cannot establish the requested ordered metadata round-trip.

The reason is structural: `decodeDocumentArchiveBytes` returns opaque `parent_pack`/`parent_spr`, and `🏪️store/🚪️io/🦀️.rs:125` identifies parent_pack as a full .spk container. `🎁️packs/🟦️.ts:28–38` explicitly says its public decodePackValue is only a container-less message codec, not the deflate-segmented document container. No available TypeScript document-container/snapshot decoder was established in this audit. Scanning compressed raw archive bytes for strings or applying the message decoder to .spk would be unsound. A maintained native document pack decoder or schema-aware .spk reader is needed to extract the actual imported asset's ordered metadata after reopen; both output and reopened document should be checked, keyed to the exact image asset. The existing native retained importer metadata fixture is source evidence only, not a mounted archive result.

An attempted `repo semio inspect --help` unexpectedly started the native Cargo ingress and source-producer preparation instead of displaying lightweight help. It was interrupted immediately (exit 130); no browser was launched. No claim is made that this command supplied a decoder or test verdict.

## Headed normal React run

Run `20261213T184038978Z-22741-hb0mdr` passed on 6186. The chooser admitted the asymmetric PNG containing ordered tEXt, zTXt and iTXt chunks, exported an editable archive, and restored all 512 × 512 pixels after reopening in a new browser context. The exact archive, its opaque parent Pack and schema carrier were retained under generated output for a semantic inspection. Ordered archived metadata is still unverified.
