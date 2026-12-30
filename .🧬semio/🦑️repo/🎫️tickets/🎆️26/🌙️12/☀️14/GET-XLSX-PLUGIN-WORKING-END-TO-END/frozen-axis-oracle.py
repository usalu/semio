from pathlib import Path

fixture = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/frozen-axis-fixtures.tsv')
for line in fixture.read_text().splitlines():
    name, *raw = line.split('\t')
    total, frozen, offset, length, a, b, c, d = map(int, raw)
    observed = list(range(a, b)) + list(range(c, d))
    expected = [i for i in range(total) if i < frozen or offset <= i < offset + length]
    assert observed == expected, name
    print(name, 'passed')
