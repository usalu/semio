# Native paged carrier and attachment codecs

Read-only audit; no product edits or Rust build. These are existing seams, not a completed PDF integration.

## Native record carrier

The native-record alias RecordBytes in 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/📐️model/🧳️ownership/🦀️.rs is PagedBytes<{isize::MAX as usize}>. PagedBytes supplies funded page reservation and a byte-source implementation. Its native DslField binding in 🗣️dsl/🧬️schema/🪆️binding/📦️bytes/🦀️.rs identifies Bytes64 and returns FieldProjectionView::BytesSource(self) at the field root. That projection can borrow pages instead of first building a contiguous generic value. The generic ToValue path materially differs: it materializes a whole contiguous byte vector, including its controlled variant.

The existing test in 🎒️pack/🌱️value/🛫️encode/🫳️borrowed/🎒️document/⏳️cursor/🧪️tests/🦀️.rs manually projects PagedBytes as a Bytes64 source, compares borrowed native Pack output with ordinary derived chunk encoding and an independent BLAKE3 hash, and checks original backing preservation. Its companion exercises cancellation and retirement. It constructs fixture bytes cold and collects output for comparison; neither fact proves bounded PDF ingestion or publication.

OwnedProjectedPackWireCursor in 🎒️pack/🌱️value/🛫️encode/🫳️borrowed/📨️wire/🦀️.rs accepts an owned FieldProjectionSource + RetireOwned + Sync, admits and borrows its original, measures and encodes into funded paged wire output, and returns both original and wire. It has explicit paid close on cancellation or failure and asserts on abandonment. Output is a second paged encoding, not zero-copy bytes or a file sink. Bytes64 and host usize capacity bound representable lengths.

Paged native receive in 🌱️value/📦️paged/🛬️receive/🦀️.rs reserves page backing through the native sequence receiver. Its existing octet test starts with an already contiguous generic byte value, so it does not establish a streaming PDF decoder. The canonical JSON tree also has an ArtifactCanonicalPagedOctets borrowed octet source; it is a separate adapter and does not by itself connect PDF storage to native Pack.

## Shared immutable ownership

SharedOriginalStorage in 🌱️value/♻️retirement/🔗️arc-custody/📦️original/🦀️.rs is the existing paid outer Arc custody seam: birth is prepared/admitted, duplicates are funded, and shared controlled retirement elects the last owner. An immutable SharedOriginalStorage<RecordBytes> is a plausible specialization if the inner pages stay exclusively owned. It is not a drop-in Clone: authorities must be explicitly transferred or retired, and implicit abandonment asserts. Existing shared-custody tests exercise another payload, not a PDF specialization. Separately, PagedBytes::share() uses its own Arc and existing retained-byte retirement does not establish paid retirement of that Arc header; nesting it would not prove missing custody. Current synchronous snapshot clone/drop paths need an owned lifecycle before adopting the paid outer carrier.

## PDF boundary and first step

PdfEmbeddedFile in ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/📄️document-metadata/🦀️.rs currently stores Vec<u8>; attachment stream roles also own a Vec<u8>, and lift clones the data. SQLite blob access and snapshot projections currently use contiguous bytes. PDF snapshot derives native receive and clone but does not already expose the borrowed record projection required by the wire cursor. Substituting a field type alone neither compiles through all adapters nor establishes paid clone, receive, persistence, or retirement.

The smallest step without a storage redesign is to extend the existing isolated paged chunk native-record test with a PDF-shaped immutable test fixture: a native Bytes64 field backed by exclusive RecordBytes, projected through the existing borrowed Pack cursor and checked against the ordinary fixture and independent hash, including empty and multi-page input and controlled cancellation. If derived native projection is available for that fixture, test it; otherwise use the already proven manual FieldProjectionSource contract and identify the missing derive support. This leaves production PDF storage unchanged and makes no claim that the fixture or a paid shared PDF owner has compiled here. Subsequent integration must separately establish funded ingestion, snapshot lifetime/custody, SQLite/other codecs, and bounded export before changing PDF fields.
