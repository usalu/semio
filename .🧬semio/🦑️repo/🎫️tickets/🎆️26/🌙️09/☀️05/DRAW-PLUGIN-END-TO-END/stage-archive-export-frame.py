from pathlib import Path
import difflib

ticket = Path(__file__).parent.resolve()
framework = Path("🧰️framework")
os_modules = framework/"🛍️products/💻️os/🔨️modules"
channel = os_modules/"📡️spr/🧵️channel"
modules = framework/"🔨️modules"
plugin = os_modules/"🔌️plugin"
changes = {}

def edit(path, old, new):
    disk = path.read_text()
    original, text = changes.get(path, (disk, disk))
    if text.count(old) != 1:
        raise ValueError(f"{path}: missing or duplicate anchor {old[:120]}")
    changes[path] = (original, text.replace(old, new, 1))

p = channel/"🎞️app-frame/🦀️.rs"
edit(p, "    /// 🗃️ Complete generation-fenced recursive document archive. CHANNEL_VERSION 16 wire addition.\n    DocumentArchive {\n        in_reply_to: u64,\n        archive: DocumentArchivePack,\n",
    "    /// 🗃️ Recursive archive and typed roster from the same fenced generation.\n    DocumentArchive {\n        in_reply_to: u64,\n        archive: DocumentArchivePack,\n        blob_roster: Vec<u8>,\n")
edit(channel/"📦️archive/🧬️schema/🦀️.rs", "pub const DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS: usize = 1_024;",
    "pub const DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS: usize = 1_024;\npub const DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES: usize = 6 + 38 * 1_024;")
p = channel/"🗜️codec/🎞️frame-codec/🦀️.rs"
edit(p, "AppFrame::DocumentArchive { in_reply_to, archive } => {", "AppFrame::DocumentArchive { in_reply_to, archive, blob_roster } => {")
edit(p, "            write_document_archive(&mut out, archive);",
    '            assert!(blob_roster.len() <= DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES, "document archive blob roster exceeded its authority");\n'
    '            protocol::write_bytes(&mut out, blob_roster);\n            write_document_archive(&mut out, archive);')
edit(p, "        26 => AppFrame::DocumentArchive { in_reply_to: protocol::read_varint_u64(bytes, &mut pos)?, archive: read_document_archive(bytes, &mut pos).await? },",
    '''        26 => {
            let in_reply_to = protocol::read_varint_u64(bytes, &mut pos)?;
            let length = usize::try_from(protocol::read_varint_u64(bytes, &mut pos)?)
                .map_err(|_| malformed("archive blob roster", pos as u64, "invalid length"))?;
            if length > DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES {
                return Err(malformed("archive blob roster", pos as u64, "exceeds its bounded extent"));
            }
            let end = pos.checked_add(length).ok_or_else(|| malformed("archive blob roster", pos as u64, "invalid extent"))?;
            let blob_roster = bytes.get(pos..end).ok_or_else(|| malformed("archive blob roster", pos as u64, "truncated"))?.to_vec();
            pos = end;
            AppFrame::DocumentArchive { in_reply_to, archive: read_document_archive(bytes, &mut pos).await?, blob_roster }
        },''')
receiving = channel/"🎞️app-frame/📥️receiving"
edit(receiving/"🧭️plan/🦀️.rs", "Identity,Finish}", "Identity,ArchiveRoster,Finish}")
edit(receiving/"🧭️plan/🦀️.rs", "26=>match index{0=>Number(0),1=>Archive,_=>Finish}", "26=>match index{0=>Number(0),1=>ArchiveRoster,2=>Archive,_=>Finish}")
edit(receiving/"🦀️.rs", "Atom::Archive=>partial.list.archive",
    "Atom::ArchiveRoster=>partial.field(source,0,false,self.limits.maximum_field_bytes.min(semio_os_channel::DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES),cx)?,Atom::Archive=>partial.list.archive")
edit(receiving/"📦️fields/🦀️.rs", "archive:std::mem::take(&mut self.archive)},", "archive:std::mem::take(&mut self.archive),blob_roster:self.b(0)},")
p = channel/"🦀️.rs"
edit(p, "DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS,DOCUMENT_ARCHIVE_MAXIMUM_BYTES", "DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS,DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES,DOCUMENT_ARCHIVE_MAXIMUM_BYTES")
edit(p, "pub const CHANNEL_VERSION: u32 = 25;", "pub const CHANNEL_VERSION: u32 = 26;")
edit(channel/"🗜️codec/🦀️.rs", "DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS,", "DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS,")
edit(channel/"🧪️tests/🔬️unit/🎞️app-frame-laws/🦀️.rs", "archive: sample_document_archive() }).await;",
    'archive: sample_document_archive(), blob_roster: b"SBR1\\0\\0".to_vec() }).await;')
edit(channel/"🏛️ownership/🧪️tests/🪦️original/🦀️.rs", "AppFrame::DocumentArchive{in_reply_to:1,archive:",
    "AppFrame::DocumentArchive{in_reply_to:1,blob_roster:Vec::new(),archive:")
edit(os_modules/"📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs",
    "AppFrame::DocumentArchive { in_reply_to, archive } if in_reply_to == seq",
    "AppFrame::DocumentArchive { in_reply_to, archive, .. } if in_reply_to == seq")
edit(plugin/"⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs",
    "protocol::AppFrame::DocumentArchive { in_reply_to: seq, archive }",
    "protocol::AppFrame::DocumentArchive { in_reply_to: seq, archive, blob_roster: Vec::new() }")

p = modules/"🪢️wire-contracts/🟦️.ts"
edit(p, "export type DocumentArchivePack =", "export const DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES = 6 + 38 * 1024;\nexport type DocumentArchivePack =")
edit(p, "readonly DocumentArchive: { readonly in_reply_to: number; readonly archive: DocumentArchivePack }",
    "readonly DocumentArchive: { readonly in_reply_to: number; readonly archive: DocumentArchivePack; readonly blob_roster: ArchiveBytes }")
p = modules/"🧾️app-channel/🎞️frame-codec/🟦️.ts"
edit(p, "{ type AppFrameValue, readDocumentArchive,", "{ type AppFrameValue, DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES, readDocumentArchive,")
edit(p, "    writeDocumentArchive(out, frame.DocumentArchive.archive);",
    '    if (frame.DocumentArchive.blob_roster.length > DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES) throw new Error("archive.blob-roster.extent");\n'
    '    writeBytes(out, frame.DocumentArchive.blob_roster);\n    writeDocumentArchive(out, frame.DocumentArchive.archive);')
edit(p, '''    case APP_FRAME_TAGS.DocumentArchive:
      return { DocumentArchive: { in_reply_to: readVarintU64(bytes, pos), archive: readDocumentArchive(bytes, pos) } };''',
    '''    case APP_FRAME_TAGS.DocumentArchive: {
      const in_reply_to = readVarintU64(bytes, pos);
      const length = readVarintU64(bytes, pos);
      if (length > DOCUMENT_ARCHIVE_BLOB_ROSTER_MAXIMUM_BYTES || length > bytes.length - pos[0]) throw new Error("archive.blob-roster.extent");
      const blob_roster = bytes.subarray(pos[0], pos[0] + length);
      pos[0] += length;
      return { DocumentArchive: { in_reply_to, archive: readDocumentArchive(bytes, pos), blob_roster } };
    }''')
edit(modules/"🧾️app-channel/🔢️request-sequence/🟦️.ts", "export const APP_CHANNEL_VERSION = 25;", "export const APP_CHANNEL_VERSION = 26;")
fixtures = channel/"🧪️tests/🧫️fixtures"
for directory in ("🎬️media-export-wire","🪪️document-identity-wire"):
    edit(fixtures/directory/"🔣️.json", '"channelVersion": 25', '"channelVersion": 26')
edit(fixtures/"🎬️media-export-wire/🧬️schema/🔣️.json", '"const": 25', '"const": 26')
out = ticket/"archive-export-frame.DRAFT.patch"
out.write_text("".join("".join(difflib.unified_diff(
    old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile=f"a/{path}", tofile=f"b/{path}"))
    for path, (old, new) in changes.items()))
print(out)
