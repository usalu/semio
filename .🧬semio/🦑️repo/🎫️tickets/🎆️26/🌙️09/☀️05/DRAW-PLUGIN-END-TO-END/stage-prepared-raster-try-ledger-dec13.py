from pathlib import Path
from zipfile import ZipFile
import difflib
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).parent
g=ticket/"🗑️generated"
z=ZipFile(g/"wgpu-frame-raster-admission-dec13.zip")
producer,= [n[5:] for n in z.namelist() if n.startswith("tree/") and "🎞️raster-reservation-and-producer/🦀️.rs" in n]
base="🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging"
pages=base+"/🗒️atlas-pages-and-raster-pages/🦀️.rs"
module=base+"/🦀️.rs"
original={producer:(g/"prepared-raster-finalization-parse.rs").read_text(),pages:(root/pages).read_text(),module:(root/module).read_text()}
files=original.copy()
a="//#endregion 🧩️PagedRasterProducer";assert files[producer].count(a)==1
files[producer]=files[producer].replace(a,(ticket/"prepared-raster-try-ledger-dec13.rs").read_text()+"\n"+a,1)
a="PREPARED_RASTER_LEDGER.lock()";assert files[pages].count(a)==1
files[pages]=files[pages].replace(a,"PREPARED_RASTER_LEDGER.try_lock()",1)
a="    PreparedRasterReservation,"
assert files[module].count(a)==1
files[module]=files[module].replace(a,"    PreparedRasterReservation, PreparedRasterFinalize, PreparedRasterFinalizeStep, PreparedRasterReserveStep, PreparedRasterClaimStep,",1)
patch=[]
for n in (producer,pages,module):
 patch.extend(difflib.unified_diff(original[n].splitlines(True),files[n].splitlines(True),fromfile="a/"+n,tofile="b/"+n))
(ticket/"prepared-raster-try-ledger-dec13.guarded.patch").write_text("".join(patch))
(g/"prepared-raster-try-ledger-producer.rs").write_text(files[producer])
(g/"prepared-raster-try-ledger-pages.rs").write_text(files[pages])
s=files[module]
import re
def path(m):
 value=m.group(1)
 if "raster-reservation-and-producer" in value: target=g/"prepared-raster-try-ledger-producer.rs"
 elif "atlas-pages-and-raster-pages" in value: target=g/"prepared-raster-try-ledger-pages.rs"
 else: target=root/base/value
 return '#[path = "'+str(target)+'"]'
s=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',path,s)
s+='\npub fn test_with_ledger_lock<T>(run: impl FnOnce() -> T) -> T { let _guard = PREPARED_RASTER_LEDGER.lock().unwrap(); run() }\n'
(g/"prepared-raster-try-ledger-root.rs").write_text(s)
print("guarded",len(files),"paths")
