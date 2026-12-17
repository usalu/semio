# 🧪 Executable language-neutral law model; the Rust owner is tested separately.
import codecs, json
from pathlib import Path

law = json.loads(Path(__file__).with_name("clipboard-text-window-law.json").read_text())
WINDOW = law["window"]

def simulate(data, width):
    original = bytes(data)
    buf = bytearray()
    output = bytearray()
    pos = scan = 0
    phase = "fill"
    seen = set()
    turns = 0
    while phase != "done":
        turns += 1
        assert turns < 30_000_000
        seen.add(phase)
        # The source tape is immutable. A completed append duplicates its prefix
        # until reset, so account for it exactly once at each cancellation cut.
        duplicate = prefix if phase in ("close", "reset") else 0
        assert bytes(output) + bytes(buf[duplicate:]) + data[pos:] == original
        # Model the original cursor and output retirement before dropping a cut.
        live_cursor = int(phase in ("append", "close"))
        live_chunk_bytes = len(output)
        retired_cursor, live_cursor = live_cursor, 0
        released_chunk_bytes, live_chunk_bytes = live_chunk_bytes, 0
        assert retired_cursor in (0, 1)
        assert not live_cursor and not live_chunk_bytes
        assert released_chunk_bytes == len(output) and original == data
        if phase == "fill":
            count = min(width, WINDOW-len(buf), len(data)-pos)
            buf.extend(data[pos:pos+count]); pos += count
            if len(buf) == WINDOW or pos == len(data):
                phase = "validate"
        elif phase == "validate":
            if scan == len(buf):
                prefix = scan
                phase = "append" if prefix else "done"
                continue
            lead = buf[scan]
            n = 1 if lead < 128 else 2 if 0xc2 <= lead <= 0xdf else 3 if 0xe0 <= lead <= 0xef else 4 if 0xf0 <= lead <= 0xf4 else 0
            if not n:
                raise UnicodeDecodeError("utf-8", bytes(buf), scan, scan+1, "invalid lead")
            part = bytes(buf[scan:min(scan+n,len(buf))])
            if len(part) < n:
                try:
                    part.decode("utf-8")
                except UnicodeDecodeError as error:
                    if error.reason != "unexpected end of data" or pos == len(data) or not scan:
                        raise
                else:
                    raise AssertionError("incomplete scalar accepted")
                prefix = scan; phase = "append"
            else:
                part.decode("utf-8")
                scan += n
        elif phase == "append":
            output.extend(buf[:prefix]); phase = "close"
        elif phase == "close":
            phase = "reset"
        else:
            del buf[:prefix]; scan = 0
            phase = "done" if pos == len(data) and not buf else "fill"
    assert bytes(original) == data
    return bytes(output), seen

for case in law["cases"]:
    text = case["prefix"] * case["prefixCount"] + case["tail"] * case.get("repeat", 1)
    data = text.encode("utf-8")
    oracle = codecs.decode(data, "utf-8", "strict")
    for width in case["widths"]:
        got, phases = simulate(data, width)
        assert got.decode("utf-8") == oracle
        assert {"fill", "validate"} <= phases
        if data:
            assert {"append", "close", "reset"} <= phases
for raw in law["invalidHex"]:
    try:
        simulate(bytes.fromhex(raw), 1)
    except UnicodeDecodeError:
        pass
    else:
        raise AssertionError("malformed UTF-8 was accepted")
print("clipboard text window law passed")
