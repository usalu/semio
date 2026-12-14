# Layout progress at 19:12 CET

## Retained export input

The real Layout export wire job formerly copied an entire received page under a one-unit fuel charge. It now copies at most 4,096 bytes per call and also limits the copy to the remaining fuel and retained byte grant. It charges the copy and cursor transfer before writing, resumes within a partially copied page, and rejects any page that would exceed the declared extent or require growing the reserved backing. The wire must reach the exact declared extent before decoding. The existing factory close path retains and retires the backing.

The six language-neutral cases include short funding, zero funding, resumption, extent error, backing error and invalid cursor. The SQLite BLOB oracle passed all six. Rustfmt parsed the real job and its test, and the scoped Git whitespace check passed. The compiled export job fixture remains unrun. The application side can reuse this funded byte copy from a verified Original page once the source owner mounts.

## SVG Original output

The fidelity engine now supports its exact caller-supplied Original image offer for SVG. It retains the encoded bytes in paid ownership and writes a MIME data URI in aligned 3,072-byte source chunks, using the existing streaming SVG output. The engine selects PNG, JPEG, GIF or WebP MIME from the signature. The input authority still has to establish that these are the authentic, validated picker bytes. Two independent base64 oracles matched seven boundary cases. The SVG engine and retirement fixtures were authored, and rustfmt parsed the sources. The actual engine fixtures and signed export remain unrun. [SVG engine evidence](FAITHFUL-SVG-ORIGINAL-ENGINE-20261213.md)

## Actual host and build state

The Layout app still needs an operation-bound authenticated Original receiver. The prior Package round can verify a receipt and drain its exact retained request cell, but it is currently unmounted in the Layout app and takes broad arguments. The real open may first produce a Pending owner. Cancellation must recover that owner from the in-flight response, issue close, and poll to the terminal receipt before retiring the host and received bytes. An operation-bound read owner needs to pin the original command Source and bind the host-issued owner internally. The existing raw-owner API was left outside this export route. [Host authority trace](retained-command-host-authority.md)

The local dependency mount is absent, with 16,926,109,696 bytes free against the 29,177,675,776-byte requirement. The replica daemon is still PID 6061 on g1-m17. No replica restart, forced publication, image setup or reclamation was started. Live Native and signed Browser acceptance, authenticated Picture Originals in all export formats, and durable Drawing creation and replay remain pending.
