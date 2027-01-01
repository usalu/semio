"""🔬️ Compare Photoshop folder markers with an independent PSD reader."""
import io
import struct
import sys
from pathlib import Path

root = Path(__file__).parent
sys.path.insert(0, str(root / "🗑️generated" / "closed-folder-deps"))
from psd_tools import PSDImage
from psd_tools.constants import SectionDivider, Tag

source = bytearray(Path(sys.argv[1]).read_bytes())
at = 26
for _ in range(2):
    length, = struct.unpack_from(">I", source, at)
    at += 4 + length
at += 4
info = at + 4
count, = struct.unpack_from(">h", source, info)
at = info + 2
flags = []
for _ in range(abs(count)):
    at += 16
    channels, = struct.unpack_from(">H", source, at)
    at += 2 + channels * 6
    flags.append(at + 10)
    at += 12
    extra, = struct.unpack_from(">I", source, at)
    at += 4 + extra
marker = source.rfind(b"lsct", info, at)
assert marker >= 0
for section, expected in [(1, SectionDivider.OPEN_FOLDER), (2, SectionDivider.CLOSED_FOLDER)]:
    for hidden in [False, True]:
        data = bytearray(source)
        struct.pack_into(">I", data, marker + 8, section)
        data[flags[-1]] = 2 if hidden else 0
        document = PSDImage.open(io.BytesIO(data))
        base, group = document
        assert group.is_group() and group.name == "Acceptance group"
        assert len(group) == 1 and group[0].name == "Acceptance masked"
        assert group.tagged_blocks.get_data(Tag.SECTION_DIVIDER_SETTING).kind == expected
        assert group.visible is not hidden
        assert base.visible and group[0].visible
print("psd-tools: open/closed group structure and independent visibility matched")
