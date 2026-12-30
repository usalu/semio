from pathlib import Path
fixture = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📊️table-model/frozen-column.tsv')
for line in fixture.read_text().splitlines():
    name, left, width, index, fixed, track, inset, rtl, x, clip_left, clip_right = line.split('\t')
    left, width, index, fixed, track, inset, clip_left, clip_right = map(int, (left, width, index, fixed, track, inset, clip_left, clip_right))
    pixels = list(range(left, left + width))
    band = pixels[-min(width, fixed * track):] if rtl == 'true' and fixed else pixels[:min(width, fixed * track)]
    expected = band if index < fixed else [pixel for pixel in pixels if pixel not in set(band)]
    assert expected == list(range(clip_left, clip_right)), name
    if x != '-':
        expected_x = (left + width - (index + 1) * track + inset) if rtl == 'true' else (left + index * track + inset)
        assert int(x) == expected_x, name
    print(name, 'passed')
