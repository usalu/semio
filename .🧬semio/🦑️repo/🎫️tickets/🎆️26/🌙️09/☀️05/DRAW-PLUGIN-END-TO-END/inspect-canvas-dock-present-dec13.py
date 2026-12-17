"""🔎 Inspect staged Shell production and final present authority."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
p=Path(__file__).parent/'🗑️generated'/'wgpu-mounted-canvas-scene-pan-dock-reuse-candidate-dec13.zip'
assert sha256(p.read_bytes()).hexdigest()=='709d9b60efebfdc51308f049259d1e8a27c3ddcc8d55d4ef17720ec7bb245793'
with ZipFile(p) as z:
 for n in z.namelist():
  if not n.endswith('.rs'):continue
  s=z.read(n).decode()
  if 'render_main_window_step' in s or 'acknowledge_present' in s:
   print(n)
   for line in s.splitlines():
    if any(w in line for w in ('render_main_window_step','acknowledge_present','present_original','present_candidate')):print(line)
