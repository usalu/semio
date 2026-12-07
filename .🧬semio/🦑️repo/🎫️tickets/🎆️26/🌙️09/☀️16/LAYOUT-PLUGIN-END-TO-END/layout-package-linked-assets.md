# Layout package linked assets

The application command promises to bundle referenced assets. The package encoder currently writes three fixed ZIP members, `document.json`, `preflight-report.json`, and `package-manifest.json`. Its Manifest branch transitions directly to CentralDirectory. The manifest serializes link IDs, paths, hashes and state, without providing an archive member for each file. The export request can therefore produce a metadata ZIP for a document with external links. The existing native package cases cover output and checkpoint behavior. A browser archive with a genuine external asset is still needed to demonstrate this gap through the command.

The required proof is an exported ZIP containing every included external asset at a validated archive member path, with byte digests independently checked against the selected asset source. Exercise shared links and unavailable sources through the actual command, verify document references resolve from the package, and exercise cancellation before publication. Internal or generated resources already represented in the document should remain distinguishable from file payloads. An export that cannot resolve a required external source needs an explicit result in the command UI.

The encoder owners are `⚙️engine/📤️export/📕️pdf-png-and-package-encoding` and the manifest cursor under `⚙️engine/📤️export/🔣️json`. The app's retained export source owner lives in `📤️export-tool-job/🧵️retained`. Establish a bounded source loan from the app's existing linked-asset read route before adding streamed members to the ZIP owner. The existing three-member cap and source-size estimate in `⏭️advance-commit-and-codec` need to account for the selected payloads.

## Source boundary and fixture

Investigation found no attached live linked-asset byte owner in `ArtifactCommandInputs`: `ImageLink` carries metadata and an optional render proxy, and the linked-asset example's hash and artifact reference are empty. The separate `BlobStore::get` returns a whole `Vec<u8>` and the native folder implementation scans owned events; it is not an original, bounded asset loan to this command. Treating the proxy or that allocating API as a genuine ready source would misrepresent custody.

The export sources package now exposes the unmounted `asset_source` boundary. `PackageAssetRequest` carries the retained original document projection, link index, document revision and operation/generation; `read_original_asset` validates the initiating Source, operation, generation, index and cancellation before polling a `PackageAssetProvider`. Its result distinguishes pending, missing and an exact `RetainedCloneRef<Vec<u8>>` loan. The provider must authenticate that the retained parent revision and exact link are bound to its original blob; this contract does not create that authority and no production provider is mounted. The byte loan is a view over an already materialized owner, not a bounded ingress implementation or a digest result. A future host producer must supply real bounded custody and may need a paged-byte loan for large blobs before this boundary is production-ready.

The fixture producer uses a genuine `FixtureSource<Vec<u8>>` and a neutral fixture with two links to one original owner, a missing link, stale revision/generation and cancellation cases. The fixture's five bytes independently produce SHA-256 `c5078c5d5e4edb0569738e4b41bb365af4d1deb1b44760dd2c3d5c995477156f` and ZIP CRC32 `e811052a`, verified with Python `hashlib` and `zlib`; the producer test asserts both links borrow the same owner and pointer. The Rust test and source have not been built: the lightweight syntax check queued behind concurrent memory-intensive jobs and was cancelled. No package encoder or app mount changed.

## Independent package-byte acceptance

The package oracle uses Python's ZIP tooling to generate byte fixtures and fflate to inspect the archive. Seven cases passed, covering shared sources, metadata-only output, omitted bytes, corrupt bytes, mismatched digest, path traversal and orphan payloads. The contract uses `assets/<sha256>` archive members. It checks document link identity, verifies the source digest independently and expects two manifest links to share one physical payload when their bytes match. These fixtures verify the oracle. The actual command still needs a genuine source-backed input and an export run.

The named Linked Asset example embeds a preview image in its DSL and supplies no original content hash or artifact reference. It is suitable for rendering checks. Use a fixture with a genuinely admitted original source to prove package byte custody.

## Manifest content identity

The manifest writer previously converted an empty link hash into a SHA-256 of the link's path. Two unrelated originals at the same path could therefore have received the same apparent content identity. The writer now emits JSON null for an unknown digest and preserves a declared digest. This also removes the JSON package's direct hashing dependency. The independent SQLite reference passed all three neutral cases, including identical paths with different hash evidence and a missing source. The Rust cursor fixture still needs to run. Original bytes and a cryptographically verified archive member still require live provider and ZIP integration.

## Host source audit

The repository's Hub blob store owns immutable content-addressed bytes in memory or on disk. Its current get operation clones or reads a complete vector, and the retained command input has no image blob provider. The reactor's natural-file custody does hold original incoming MediaIn bytes during import, then donates the inline input to the importer and rejects a blob-hash-only source. Neither route currently keeps a Layout ImageLink bound to its asset's immutable bytes through a later Package invocation. The missing host path is persistent content ownership plus a read port that authenticates the link and lends bounded original bytes. Layout's render proxy is a separate field and remains insufficient evidence of custody.

## Manifest member receipts

The manifest writer accepts only a finished ZIP `AssetEntry` for an included payload. It derives both the member path and the SHA-256 text from that entry, so two links can point to the same already-written member without inventing a second digest. Links without a completed member explicitly emit `member: null`. A known declared source hash remains visible even when the archive has no payload for it. The ZIP writer allows the original members to finish after document and preflight, before manifest serialization. Its existing central directory still checks local and central entry custody before sealing.

The Rust fixture writes one real ZIP member and uses the resulting entry for two links, preserving a third unresolved link. Six independent SQLite/hashlib row cases and Rust syntax checks passed. The retained Package coordinator still has to collect these entries and pass them to the live manifest path using a real Hub asset provider.

## Document round-trip of native image links

The bounded package document encoder used to write the proxy, path and hash while omitting `artifactKind` and `artifactRef`. Restoring that document could produce a visible proxy with no way to reopen its native source. The encoder now resolves and escapes both fields from the original link and omits each empty field as prescribed by the model. The export preflight bounds both strings before serialization.

The Rust regression checks attachment identity, proxy-only links, each independently optional field and escaping. Five source files passed the pinned Rust 2021 parser, and four independent Python JSON cases passed. The native regression and package round-trip have yet to run. The current immutable browser build predates this export change.

## Required native source admission

Package manifest serialization now refuses an active native artifact reference unless its original payload produced a finished ZIP member. The retained export reports the stable app fault `layout.export.package.original-source-unavailable`. Layout registers an English and German notice for that fault. Proxy-only links continue through as document metadata. A reference already marked missing remains explicitly missing in the preflight and manifest with no member.

The native-source fixture covers the distinction between an active reference with no member, an explicitly missing reference, and an active reference accompanied by a finished ZIP entry. Eight total manifest/reference cases passed the independent Python verification, and six Rust files parsed under the actual Rust 2021 edition. The full command refusal and success journeys require an actual build, with the original Hub provider and archive coordinator still pending for success.

## Retained export core handoff

The export core finishes the document and preflight local records before requesting original asset turns. The retained Package entry point accepts a single asset owner across the job record and advances it under the original operation's work grant. Manifest serialization reads finished link-to-member receipts from that owner. The core also replays the owner's entries in original ordinal order and seals the ZIP only after the local/central entry chain agrees. Package runs without an asset owner use the same path with zero asset members. A native reference still needs its verified payload receipt.

The new engine fixture advances an original Package operation with a fixture asset owner and checks the sealed ZIP's local bytes and manifest member. Nine changed Rust files parsed under the actual Rust 2021 edition and whitespace checks passed. The native fixture has not been compiled or run. The production Editor still needs the concrete retained archive owner, the Hub transport providing authenticated pages, and the registered command to call this entry point.
