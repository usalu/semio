"""🪢 Stage the exact prepared ledger child against the current frame owner."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
root=Path.cwd().resolve()
ticket=Path(__file__).resolve().parent
g=ticket/"🗑️generated"
parent=g/"wgpu-mounted-canvas-native-frame-current-dec13.zip"
expected="ad9b370cc42868345b72caa223bd65d9df059a28b5fe27f8dec90591df1fbaf9"
digest=lambda data:sha256(data).hexdigest()
assert digest(parent.read_bytes())==expected
base="🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging"
producer=base+"/🎞️raster-reservation-and-producer/🦀️.rs"
pages=base+"/🗒️atlas-pages-and-raster-pages/🦀️.rs"
module=base+"/🦀️.rs"
paths=[producer,pages,module]
with ZipFile(parent) as z:
 manifest=json.loads(z.read("stage.json"))
 current={path:(z.read("tree/"+path) if path in manifest["outputs"] else (root/path).read_bytes()) for path in paths}
 for path in paths:
  if path in manifest["outputs"]: assert digest(current[path])==manifest["outputs"][path]
  if path in manifest["bases"]: assert digest((root/path).read_bytes())==manifest["bases"][path]
 originals={path:current[path].decode() for path in paths}
 assert originals[producer].count("//#endregion 🧩️PagedRasterProducer")==1
 assert originals[pages].count("PREPARED_RASTER_LEDGER.lock()") == 1
 assert originals[module].count("    PreparedRasterReservation, PreparedRasterFinalize, PreparedRasterFinalizeStep,")==1
 updated={producer:originals[producer].replace("//#endregion 🧩️PagedRasterProducer",(ticket/"prepared-raster-try-ledger-dec13.rs").read_text()+"\n//#endregion 🧩️PagedRasterProducer",1),pages:originals[pages].replace("PREPARED_RASTER_LEDGER.lock()","PREPARED_RASTER_LEDGER.try_lock()",1),module:originals[module].replace("    PreparedRasterReservation, PreparedRasterFinalize, PreparedRasterFinalizeStep,","    PreparedRasterReservation, PreparedRasterFinalize, PreparedRasterFinalizeStep, PreparedRasterReserveStep, PreparedRasterClaimStep,",1)}
 probes=["prepared-real-ledger-producer.rs","prepared-real-ledger-pages.rs","prepared-real-ledger-root.rs"]
 assert all(updated[path].encode()==(g/probe).read_bytes() for path,probe in zip(paths,probes))
 bases={path:manifest["bases"][path] if path in manifest["bases"] else digest(current[path]) for path in paths}
 dependencies={path:digest(current[path]) for path in paths if path in manifest["outputs"]}
 child={"id":"wgpu-canvas-prepared-try-ledger-child-dec13","parent":{"name":parent.name,"sha256":expected},"bases":bases,"dependencies":dependencies,"outputs":{path:digest(updated[path].encode()) for path in paths},"requires":[],"evidence":["20261213T065935584Z-23004-0nhnie","20261213T070109295Z-25160-kzun9m"],"guard":"Private candidate; real app producer adoption, panic recovery and native wall-time proof remain open."}
 entries={"stage.json":json.dumps(child,ensure_ascii=False,sort_keys=True).encode(),**{"tree/"+path:updated[path].encode() for path in paths}}
 output=g/(child["id"]+".zip")
 with ZipFile(output,"w") as archive:
  for name,data in sorted(entries.items()):archive.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
with ZipFile(output) as archive:
 assert archive.testzip() is None
 assert all(archive.read(k)==v for k,v in entries.items())
print(output.name,digest(output.read_bytes()),len(paths))
