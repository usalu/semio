from pathlib import Path

ticket = Path(__file__).parent
source = (ticket / 'draw-cancel-marker.DRAFT.patch').read_text()
base = Path('✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🖼️image/🧬️blob')
for before, after in [('draw-reserved-native-receipt.rs', 'receipt.rs'), ('draw-reserved-blob-flow.rs', 'blob_flow.rs')]:
    old = str(ticket / before)
    assert source.count(old) == 2
    source = source.replace(old, str(base / after))
(ticket / 'draw-cancel-production.DRAFT.patch').write_text(source)
