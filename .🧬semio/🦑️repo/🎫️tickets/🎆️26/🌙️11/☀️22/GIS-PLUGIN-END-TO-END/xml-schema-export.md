# XML Schema Export

The V24 frozen source and live source both imported XML_DOCUMENT_SCHEMA_LEAVES from the snapshot crate, which exports no such symbol. The schema crate already owns the registry dependency, the XML document export, and the snapshot descriptor. Its XML_DOCUMENT_SCHEMA_LEAVES now directly references the five authored snapshot leaves. No registry dependency was added to the snapshot crate.

The Rust leaf is the authored shared XML document model at snapshot/🦀️.rs; the separately mounted snapshot/🧬️state/🦀️.rs defines XmlSnapshot. The TypeScript, GraphQL, JSON Schema and protobuf siblings declare the snapshot and document contracts. XML uses the leaves for its document export and snapshot descriptor; SVG, XLSX, DOCX and PPTX consume the same XML schema export. Physical repo-3 at receipt 2d28c62f1562 independently has the same five-leaf definition; it is not evidence for the earlier V21 receipt.

A repo-managed light Node check verified all five files exist and are nonempty, the Rust model and state definitions exist, both XML registry references resolve to the local constant text, and all four downstream source consumers reference the XML schema export. This is a static check, not a Rust compile. The parent owns the build retry. No behavioral change or fixture change was made.

Touched source: ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🦀️.rs.

## December 3, 15:54 Berlin update

The repaired XML schema produced a fresh native Cargo compiler artifact in V25 on cut `2d2d4130df59`. Cargo continued into the next XML schema crate, clearing V24's E0432. The Map test binary and archive-load verdict remain pending in this invocation.
