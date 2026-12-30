from pathlib import Path
fixture = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/🌲️tree-metrics-and-window-measures/table-band-spacers.tsv')
for line in fixture.read_text().splitlines():
    name, *values = line.split('\t')
    total, offset, length, fixed, lead, trail = map(int, values)
    observed = set(range(fixed)) | set(range(offset, offset + length - fixed))
    missing = set(range(total)) - observed
    assert missing == set(range(fixed, offset)) | set(range(offset + length - fixed, total)), name
    assert len(set(range(fixed, offset))) == lead, name
    assert len(set(range(offset + length - fixed, total))) == trail, name
    print(name, 'passed')
