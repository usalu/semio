"""📦️ Stage paid raster routes only against the exact authored traversal archive."""
from pathlib import Path
import hashlib,zipfile
p=Path(__file__).resolve().parent;source=p/'🗑️generated/draw-trace-funded-preorder-dec12.zip';target=p/'🗑️generated/draw-credited-routes-dec12.zip'
def digest(data):return hashlib.sha256(data).hexdigest()
assert digest(source.read_bytes())=='054c47dbecce3d8122fe7c5bf71ec30481f4dce11b717f2337aac424d8d89d61'
pre=(p/'draw-credited-preorder-dec12.rs').read_bytes();graph=(p/'draw-credited-graph-dec12.rs').read_bytes()
assert digest(pre)=='cbc7dbb6f94ae915db8032f473b7918e472cb788c239522371950e400821081d'
assert digest(graph)=='6f7cf2071ca24fb3c0e8350b45d7a099de12814c04a2ce54b632d90054e9c766'
with zipfile.ZipFile(source) as a,zipfile.ZipFile(target,'w',compression=zipfile.ZIP_DEFLATED) as b:
 for n in a.namelist():
  data=pre if n.endswith('🌳️preorder.rs') else graph if n.endswith('🗺️graph.rs') else a.read(n)
  b.writestr(n,data)
print('staged',digest(target.read_bytes()))
