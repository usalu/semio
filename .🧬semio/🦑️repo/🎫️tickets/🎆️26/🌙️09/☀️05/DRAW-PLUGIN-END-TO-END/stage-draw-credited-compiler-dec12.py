"""📦️ Stage credited selector compiler only against exact traversal input."""
from pathlib import Path
import hashlib,zipfile
p=Path(__file__).resolve().parent;source=p/'🗑️generated/draw-trace-funded-preorder-dec12.zip';target=p/'🗑️generated/draw-credited-compiler-guarded-dec12.zip'
def digest(data):return hashlib.sha256(data).hexdigest()
assert digest(source.read_bytes())=='054c47dbecce3d8122fe7c5bf71ec30481f4dce11b717f2337aac424d8d89d61'
choices=[('🌳️preorder.rs','draw-credited-preorder-dec12.rs','cbc7dbb6f94ae915db8032f473b7918e472cb788c239522371950e400821081d'),('🗺️graph.rs','draw-credited-graph-dec12.rs','6f7cf2071ca24fb3c0e8350b45d7a099de12814c04a2ce54b632d90054e9c766'),('🧵️compiler.rs','draw-credited-compiler-dec12.rs','6268a60f284071feda13bb5fa24bc7f2c198cd629181b0455cfc0de5371be82b')]
replacements={suffix:(p/name).read_bytes() for suffix,name,_ in choices}
for suffix,_,expected in choices:assert digest(replacements[suffix])==expected
with zipfile.ZipFile(source) as a,zipfile.ZipFile(target,'w',compression=zipfile.ZIP_DEFLATED) as b:
 for entry in a.infolist():
  data=next((v for suffix,v in replacements.items() if entry.filename.endswith(suffix)),None)
  b.writestr(entry,data if data is not None else a.read(entry.filename))
print('staged',digest(target.read_bytes()))
