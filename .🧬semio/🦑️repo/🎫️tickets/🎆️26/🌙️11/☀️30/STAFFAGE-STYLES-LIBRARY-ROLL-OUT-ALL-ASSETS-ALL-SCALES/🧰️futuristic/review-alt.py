"""🩰 Render named alternate poses independently of rollout group evidence."""
from pathlib import Path
import subprocess,sys
ticket=Path(__file__).resolve().parents[1]
folder=ticket/'🗑️generated/futuristic/pose-repair'
folder.mkdir(exist_ok=True,parents=True)
cases={'dancer':{'releve-first':(50,100,500)},'jogger':{'stretch-stand':(500,)},'elderly-with-cane':{'cane-planted':(50,100,200,500)},'leaning-person':{'pushing-off':(50,100,200,500),'leaning-arms-folded':(100,200)}}
for slug,poses in cases.items():
 if sys.argv[1:] and slug not in sys.argv[1:]: continue
 for pose,scales in poses.items():
  for scale in scales:
   args=['repo','tools','exec','--light','bun','--',str(Path(__file__).with_name('🔭️look-c.ts')),'--asset',slug,'--pose',pose,'--scale',str(scale),'--out',str(folder.resolve()),'--row','220','--px-per-mm','5']
   result=subprocess.run(args,capture_output=True,text=True,check=True)
   (folder/f'{slug}-{scale}-{pose}.txt').write_text(result.stdout+result.stderr)
