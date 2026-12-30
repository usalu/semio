from pathlib import Path
fixture = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-pointer.tsv')
for line in fixture.read_text().splitlines():
    name, left, width, x, columns, rtl, expected = line.split('\t')
    left, width, x, columns = map(int, (left, width, x, columns))
    tracks = [((left + width - 192 * (i + 1), left + width - 192 * i) if rtl == 'true' else (left + 192 * i, left + 192 * (i + 1))) for i in range(columns)]
    result = next((i for i, (start, end) in enumerate(tracks) if left <= x < left + width and start <= x < end), None)
    assert result == (None if expected == '-' else int(expected)), name
    print(name, 'passed')
