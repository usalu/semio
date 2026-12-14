for n in (0, 1023, 1024, 1025, 6145):
    value = "A" * n + "€"
    data = value.encode("utf-8")
    chunks = []
    start = 0
    while start < len(data):
        end = min(start + 1024, len(data))
        while end < len(data) and data[end] & 0xC0 == 0x80:
            end -= 1
        assert end > start
        chunks.append(data[start:end].decode("utf-8"))
        start = end
    assert "".join(chunks) == value
    assert all(len(chunk.encode("utf-8")) <= 1024 for chunk in chunks)
print("UTF-8 boundaries and multipage reconstruction verified")
