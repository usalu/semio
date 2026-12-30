from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
root=Path(__file__).resolve().parents[7]
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging")
paths=[(p/"🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs",2),(p/"🔲️windows/📨️command-dispatch/🦀️.rs",1),(p/"🚰️frame-pumps/🥾️boot/🦀️.rs",2),(p/"🪝️window-actions/🧩️session-and-topology/🦀️.rs",1)]
import re
patch=[];pins=[]
for path,expected in paths:
 before=(root/path).read_text()
 def add(match):
  block=match.group(0)
  if 'recent_window_ids:' in block or '..' in block:return block
  return block.replace('window_instances:', 'recent_window_ids: Vec::new(),\n'+match.group(1)+'window_instances:',1)
 after,count=re.subn(r'ViewModel\s*\{(?:(?!\n\s*\};|\n\s*\},).)*?\n(\s*)window_instances:',add,before,flags=re.S)
 assert count==expected,(path,count,expected)
 patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
 pins.append('- '+str(path)+': '+sha256(before.encode()).hexdigest()+' -> '+sha256(after.encode()).hexdigest())
Path(__file__).with_name('bim-wgpu-view-literals.patch').write_text(''.join(patch))
Path(__file__).with_name('bim-wgpu-view-literals-pins.md').write_text('# WGPU ViewModel constructor pins\n\n'+'\n'.join(pins)+'\n')
