from pathlib import Path
from difflib import unified_diff
root=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs")
asset=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🖼️asset/🦀️.rs")
ticket=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
old=root.read_text()
query=(ticket/'viewer-mount-display-query.rs').read_text()
marker='/// 🎯️ Borrow geometry only while every captured source lane matches the mounted live revision.'
assert old.count(marker)==1 and 'fn with_display_query' not in old
new=old.replace(marker,query+'\n#[path = "🖼️asset/🦀️.rs"]\npub mod asset;\n\n'+marker)
original=asset.read_text()
needle='stamp.matches(query.source,query.build,std::ptr::from_ref(asset.image.as_ref()) as usize));let bytes=current.then(||uri.uri.bytes(query.source,stamp.index)).flatten();'
replacement='stamp.matches(query.source,query.build,std::ptr::from_ref(asset.image.as_ref()) as usize)&&uri.uri.matches_asset(query.source,stamp.index,asset));let bytes=current.then(||uri.uri.bytes(query.source,stamp.index)).flatten();'
assert original.count(needle)==1
updated=original.replace(needle,replacement)
patch=''.join(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(root),tofile='b/'+str(root)))+''.join(unified_diff(original.splitlines(keepends=True),updated.splitlines(keepends=True),fromfile='a/'+str(asset),tofile='b/'+str(asset)))
(ticket/'viewer-mount-raster.partial.patch').write_text(patch)
