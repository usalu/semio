"""📏 Replays payload-free archive extent admission on the pinned Pages renderer."""

import sys
from pathlib import Path


checkout = Path(sys.argv[1])
wire = Path("🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts")
facet = Path("🧰️framework/📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts")
renderer = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
size = renderer / "🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts"
loader = renderer / "🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts"


def patch(path, before, after):
    destination = checkout / path
    original = destination.read_text()
    if after in original:
        return
    if original.count(before) != 1:
        raise ValueError(f"Pinned archive source changed at {path}")
    destination.write_text(original.replace(before, after))


def block(path, old_start, new_start, end):
    original = (checkout / path).read_text()
    current = path.read_text()
    after = current[current.index(new_start):current.index(end)]
    if after in original:
        return
    before = original[original.index(old_start):original.index(end)]
    patch(path, before, after)


block(wire, "/** 🗃️ Canonical persisted", "function measureDocumentArchive", "/** 🗃️ Decodes one exact")
patch(facet, "decodeHubRejectionMessagesV1, encodeDocumentArchiveBytes", "decodeHubRejectionMessagesV1, documentArchiveEncodedByteLengthV1, encodeDocumentArchiveBytes")
block(size, "function measureArchiveV1", "function archiveContentExcessV1", "export const DOCUMENT_TOO_LARGE_LABELS_V1")
patch(size, "decodeDocumentArchiveBytes, encodeDocumentArchiveBytes", "decodeDocumentArchiveBytes, documentArchiveEncodedByteLengthV1, encodeDocumentArchiveBytes")
patch(loader, "    const archiveBytes = encodeDocumentArchiveBytes(archive);\n    if (archiveBytes.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error(\"document-backbone.archive-capacity\");", "    documentArchiveEncodedByteLengthV1(archive);")
patch(loader, "DOCUMENT_ARCHIVE_MAXIMUM_BYTES, encodeDocumentArchiveBytes, type DocumentArchivePack", "documentArchiveEncodedByteLengthV1, type DocumentArchivePack")
