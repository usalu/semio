# 🧪 Independent windowing experiment; does not execute the Rust candidate.
import codecs

def windowed(data, width):
    pending = b""
    result = []
    pos = 0
    while pos < len(data):
        take = min(width, 1024 - len(pending), len(data) - pos)
        pending += data[pos:pos + take]
        pos += take
        if len(pending) != 1024 and pos != len(data):
            continue
        try:
            pending.decode("utf-8")
            end = len(pending)
        except UnicodeDecodeError as error:
            if error.reason != "unexpected end of data" or pos == len(data):
                raise
            end = error.start
        assert end or not pending
        result.append(pending[:end].decode("utf-8"))
        pending = pending[end:]
    assert not pending
    return "".join(result)

cases = ["", "🙂", "a" * 1023 + "🙂" + "漢", "=" + ("🙂漢a" * 300000), "'" + ("e\u0301" * 400000)]
for value in cases:
    encoded = value.encode("utf-8")
    oracle = codecs.decode(encoded, "utf-8", "strict")
    for width in (1, 3, 1024, 4096):
        assert windowed(encoded, width) == oracle
for invalid in (b"\xff", b"a" * 1023 + b"\xf0\x9f", b"a" * 1023 + b"\xf0x"):
    try:
        windowed(invalid, 3)
    except UnicodeDecodeError:
        pass
    else:
        raise AssertionError("invalid input accepted")
print("window oracle passed")
