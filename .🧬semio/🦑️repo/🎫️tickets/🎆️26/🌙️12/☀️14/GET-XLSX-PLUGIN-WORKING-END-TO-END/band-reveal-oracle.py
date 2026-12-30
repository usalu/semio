from pathlib import Path
fixture = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/band-reveal-fixture.tsv')
for line in fixture.read_text().splitlines():
    name, *fields = line.split('\t')
    total, offset, length, fixed, target = map(int, fields[:5])
    expected = None if fields[5] == '-' else tuple(map(int, fields[5:]))
    if fixed > length or offset < fixed or offset + length - fixed > total or target >= total:
        result = None
    elif target in set(range(fixed)) | set(range(offset, offset + length - fixed)):
        result = (offset, length)
    elif length == fixed:
        result = None
    else:
        result = (min(total - (length - fixed), max(fixed, target - (length - fixed) // 2)), length)
    assert result == expected, name
    print(name, 'passed')
