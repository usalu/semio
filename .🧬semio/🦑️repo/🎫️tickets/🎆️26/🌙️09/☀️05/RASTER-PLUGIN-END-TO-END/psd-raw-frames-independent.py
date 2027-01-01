"""🧪️ Verify the neutral Raw PSD/PSB framing and editable pixels using psd-tools."""
from io import BytesIO
from pathlib import Path
import struct
import sys

ticket = Path(__file__).parent
sys.path.insert(0, str(ticket / "🗑️generated/plane-proof"))
from psd_tools import PSDImage

fixtures = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️encode/raw-rgb-frames.tsv")
rows = []
for name, version, span in (("psd", 1, "I"), ("psb", 2, "Q")):
    for planes in (3, 4):
        for layered in (0, 1):
            size = struct.Struct(">" + span)
            header = struct.pack(">4sH6xHIIHHII", b"8BPS", version, planes, 1, 3, 8, 3, 0, 0)
            count = struct.pack(">h", -1 if planes == 4 else 1) if layered else b""
            extra = struct.pack(">I", 0) * 2 + b"\x03One"
            if layered:
                unicode_name = struct.pack(">I", 3) + "One".encode("utf-16be")
                unicode_name += b"\0" * ((-len(unicode_name)) % 4)
                extra += b"8BIMluni" + struct.pack(">I", len(unicode_name)) + unicode_name
            record = struct.pack(">iiiiHh", 0, 0, 1, 3, 1, 0) + size.pack(5)
            record += b"8BIMnorm\xff\x00\x00\x00" + struct.pack(">I", len(extra)) + extra
            payload = record + b"\x00\x00\x01\x02\x03" if layered else b""
            padding = b"\0" * ((-len(count + payload)) % 4)
            prefix = header + size.pack(size.size + len(count + payload + padding) + 4)
            prefix += size.pack(len(count + payload + padding)) + count
            suffix = padding + b"\0" * 6
            merged = b"\x1f\x20\x21" * planes
            binary = prefix + payload + suffix + merged
            doc = PSDImage.open(BytesIO(binary))
            if doc.size != (3, 1) or len(doc) != layered or doc.depth != 8:
                raise ValueError(f"{name} returned incompatible structure")
            if layered and (doc[0].name != "One" or list(doc[0].topil(channel=0).get_flattened_data()) != [1, 2, 3]):
                raise ValueError(f"{name} returned the wrong editable data")
            rows.append(f"{name}\t{planes}\t{layered}\t{prefix.hex()}\t{suffix.hex()}\t{len(binary)}")
expected = "\n".join(rows) + "\n"
if "--author" in sys.argv:
    fixtures.write_text(expected)
elif fixtures.read_text() != expected:
    raise ValueError("the neutral frames differ from the independently parsed frames")
print(f"{len(rows)} PSD and PSB framing cases accepted by psd-tools")
