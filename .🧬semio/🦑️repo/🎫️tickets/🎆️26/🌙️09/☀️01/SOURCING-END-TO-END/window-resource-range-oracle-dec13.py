from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🧪️tests/text-range.txt"
rows = fixture.read_text().splitlines()
for row in rows:
    prefix, scalar, suffix, *expected = row.split("|")
    data = ("a" * int(prefix) + scalar + "z" * int(suffix)).encode("utf-8")
    edges = [0]
    for i in range(131072, len(data), 131072):
        while True:
            try:
                data[:i].decode("utf-8")
                break
            except UnicodeDecodeError:
                i -= 1
        edges.append(i)
    edges.append(len(data))
    assert edges == list(map(int, expected))
    assert "".join(data[a:b].decode("utf-8") for a,b in zip(edges,edges[1:])).encode("utf-8") == data
print(len(rows), "UTF-8 paging oracle cases passed")
