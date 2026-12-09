from pathlib import Path
root = Path('🧰️framework/🔨️modules/🌱️value')
checks = {
 '🧬️retained-clone/🗺️ordered-map/🔁️clone-cursor/🦀️.rs': ['retained-clone.ordered-map'],
 '📽️projection/🧮️array/🦀️.rs': ['projection.array'],
 '📽️projection/🧬️clone/🦀️.rs': ['projection.clone'],
 '🛬️decode/🧳️owned/🧩️record/🌳️source/🗝️key-frame.rs': ['decode.record.key-frame'],
 '🛬️decode/🧳️owned/🔗️sealed-shared-receiver/🦀️.rs': ['decode.shared.subset', 'decode.shared.full'],
 '🛬️decode/🧳️owned/🏗️record-machine/🔀️enum/🦀️.rs': ['decode.record.enum'],
 '🛬️decode/🧳️owned/🏗️record-machine/🦀️.rs': ['decode.record.subset', 'decode.record.full'],
 '🛬️decode/🧳️owned/🌳️value/🦀️.rs': ['decode.option', 'decode.sequence'],
}
for name, ids in checks.items():
 text=(root/name).read_text()
 for identity in ids:
  assert f'"{identity}"' in text, (name, identity)
