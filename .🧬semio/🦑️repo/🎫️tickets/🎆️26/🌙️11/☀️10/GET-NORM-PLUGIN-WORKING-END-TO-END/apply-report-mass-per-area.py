from pathlib import Path
import hashlib,io,os,sys,tarfile
files=[Path(p) for p in sys.argv[2:]]
out=Path(sys.argv[1])
r={
 0: [['        "Velocity"\n', '        "Velocity",\n        "MassPerArea"\n']],
 1: [['  Velocity\n', '  Velocity\n  MassPerArea\n']],
 2: [('  QUANTITY_KIND_VELOCITY = 19;\n','  QUANTITY_KIND_VELOCITY = 19;\n  QUANTITY_KIND_MASS_PER_AREA = 20;\n')],
 3: [[' | "Velocity";', ' | "Velocity" | "MassPerArea";'], [', "Velocity");', ', "Velocity", "MassPerArea");']],
 4: [['    Velocity,\n', '    Velocity,\n    MassPerArea,\n']],
 5: [('            F::Mass => QuantityKind::Mass,\n','            F::Mass => QuantityKind::Mass,\n            F::AreaDensity => QuantityKind::MassPerArea,\n')],
 6: [('        QuantityKind::Mass => format!("{:.3} kg", quantity.value),\n','        QuantityKind::Mass => format!("{:.3} kg", quantity.value),\n        QuantityKind::MassPerArea => format!("{:.3} kg/m²", quantity.value),\n')],
 7: [['    Velocity,\n', '    Velocity,\n    MassPerArea,\n'], ['            QuantityKind::Mass => VdiQuantityKind::Mass,\n', '            QuantityKind::Mass => VdiQuantityKind::Mass,\n            QuantityKind::MassPerArea => VdiQuantityKind::MassPerArea,\n'], ['            VdiQuantityKind::Mass => QuantityKind::Mass,\n', '            VdiQuantityKind::Mass => QuantityKind::Mass,\n            VdiQuantityKind::MassPerArea => QuantityKind::MassPerArea,\n']],
 8: [['        "velocity"\n', '        "velocity",\n        "massPerArea"\n']],
 9: [['        "velocity"\n', '        "velocity",\n        "massPerArea"\n']],
 10: [[' | "velocity";', ' | "velocity" | "massPerArea";'], [', "velocity");', ', "velocity", "massPerArea");']],
 11: [[' | "velocity";', ' | "velocity" | "massPerArea";'], [', "velocity");', ', "velocity", "massPerArea");']],
 12: [('VdiQuantityKind::Mass=>"mass",','VdiQuantityKind::Mass=>"mass",VdiQuantityKind::MassPerArea=>"massPerArea",'),('"mass"=>Ok(VdiQuantityKind::Mass),','"mass"=>Ok(VdiQuantityKind::Mass),"massPerArea"=>Ok(VdiQuantityKind::MassPerArea),')],
 13: [('case"mass":case"time":','case"mass":case"massPerArea":case"time":')],
 14: [['    "velocity"\n', '    "velocity",\n    "massPerArea"\n']],
 15: [("'mass','time'","'mass','massPerArea','time'")],
 16: [('"mass","time"','"mass","massPerArea","time"')],
 17: [('QuantityKind::Mass,','QuantityKind::MassPerArea,',6)],
}
assert len(files)==len(r)==len(set(files))
contents={}
for index,path in enumerate(files):
 before=path.read_bytes()
 source=before.decode()
 for old,new,*count in r[index]:
  assert source.count(old)==(count[0] if count else 1),(index,source.count(old),old)
  source=source.replace(old,new)
 contents[path]=(before,source.encode())
if "--apply" not in os.environ.get("SEMIO_AREA_MASS_MODE",""):
 print("All guarded sites ready",len(contents))
else:
 archive=out/"mass-per-area-shared-preimages-0149.tgz"
 with tarfile.open(archive,"x:gz") as w:
  for index,(path,(before,after)) in enumerate(contents.items()):
   header=tarfile.TarInfo(f"{index}/{path.name}"); header.size=len(before)
   w.addfile(header,io.BytesIO(before))
 with tarfile.open(archive) as w:
  for index,(path,(before,after)) in enumerate(contents.items()): assert w.extractfile(f"{index}/{path.name}").read()==before
  for index,(path,(before,after)) in enumerate(contents.items()):
   tmp=out/f"area-mass-{index}.pending"
   with tmp.open("xb") as f: f.write(after)
   tmp.chmod(path.stat().st_mode & 0o777)
 assert all(p.read_bytes()==before for p,(before,_) in contents.items())
 for index,(path,(before,after)) in enumerate(contents.items()):
  assert path.read_bytes()==before
  os.replace(out/f"area-mass-{index}.pending",path)
 assert all(p.read_bytes()==after for p,(_,after) in contents.items())
 print("Preserved and verified",len(contents),"source files", hashlib.sha256(archive.read_bytes()).hexdigest())
