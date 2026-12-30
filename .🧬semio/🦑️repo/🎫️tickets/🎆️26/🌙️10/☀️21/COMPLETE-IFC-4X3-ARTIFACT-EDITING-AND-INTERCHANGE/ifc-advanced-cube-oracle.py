"""🧊 Inspect the original advanced BRep with IfcOpenShell."""
import hashlib,json,math,sys
from pathlib import Path
sys.path.insert(0,sys.argv[1])
import ifcopenshell,ifcopenshell.geom
from ifcopenshell.util.shape import get_volume
p=Path(sys.argv[2]);assert hashlib.sha256(p.read_bytes()).hexdigest()=="c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161"
f=ifcopenshell.open(str(p));brep=f.by_id(180)
faces=list(brep.Outer.CfsFaces)
settings=ifcopenshell.geom.settings();settings.set("mesher-linear-deflection",0.0005);settings.set("mesher-angular-deflection",0.1);settings.set("use-world-coords",True)
try:
 shape=ifcopenshell.geom.create_shape(settings,f.by_id(181));g=shape.geometry
 v=list(g.verts); bounds=([[min(v[i::3]) for i in range(3)],[max(v[i::3]) for i in range(3)]] if v else None)
 indices=list(g.faces);edges={};signed=0.0
 for i in range(0,len(indices),3):
  a,b,c=indices[i:i+3]
  for x,y in ((a,b),(b,c),(c,a)):
   key=(min(x,y),max(x,y));n,d=edges.get(key,(0,0));edges[key]=(n+1,d+(1 if x<y else -1))
  ax,ay,az=v[3*a:3*a+3];bx,by,bz=v[3*b:3*b+3];cx,cy,cz=v[3*c:3*c+3]
  signed+=(ax*(by*cz-bz*cy)+ay*(bz*cx-bx*cz)+az*(bx*cy-by*cx))/6
 topology={"edgeCount":len(edges),"badIncidence":sum(n!=2 for n,d in edges.values()),"badOrientation":sum(d!=0 for n,d in edges.values()),"signedVolume":signed}
 print(json.dumps({"topology":topology,"ifcopenshell":ifcopenshell.version,"brepFaces":[{"id":x.id(),"surface":x.FaceSurface.is_a(),"orientation":x.SameSense} for x in faces],"vertices":len(v)//3,"triangles":len(g.faces)//3,"volume":abs(get_volume(g)) if v else None,"bounds":bounds,"log":ifcopenshell.get_log()}))
except Exception as e:print(json.dumps({"ifcopenshell":ifcopenshell.version,"error":str(e),"brepFaces":[{"id":x.id(),"surface":x.FaceSurface.is_a()} for x in faces]}))
