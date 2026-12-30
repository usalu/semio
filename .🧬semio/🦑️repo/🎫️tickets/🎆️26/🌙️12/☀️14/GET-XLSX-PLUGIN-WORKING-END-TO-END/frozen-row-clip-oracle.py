from pathlib import Path
fixture = Path('🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/frozen-row-clip.tsv')
for line in fixture.read_text().splitlines():
    name, a, b, low, high, reverse, expected_a, expected_b = line.split('\t')
    a, b, low, high, expected_a, expected_b = map(int, (a, b, low, high, expected_a, expected_b))
    frame = set(range(a, b))
    admissible = {i for i in frame if (i < low if reverse == 'true' else i >= high)}
    assert admissible == set(range(expected_a, expected_b)), name
    print(name, 'passed')
