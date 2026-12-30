from decimal import Decimal as D
from pathlib import Path
fixture = Path('🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/frozen-column-origin.tsv')
for line in fixture.read_text().splitlines():
    name, frame, width, row, child, origin, index, track, rtl, expected = line.split('\t')
    frame, width, row, child, origin, index, track, expected = map(D, (frame, width, row, child, origin, index, track, expected))
    if rtl == 'true':
        content_edge = row - (index + 1) * track
        viewport_edge = frame + width - (index + 1) * track
    else:
        content_edge = index * track
        viewport_edge = frame + index * track
    assert origin + child + expected - viewport_edge == child - content_edge, name
    print(name, 'passed')
