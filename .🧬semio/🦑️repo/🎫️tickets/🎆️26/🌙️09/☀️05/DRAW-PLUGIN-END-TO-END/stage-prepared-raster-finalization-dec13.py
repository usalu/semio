from pathlib import Path
from zipfile import ZipFile
import difflib
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).parent
z=ZipFile(ticket/"🗑️generated/wgpu-frame-raster-admission-dec13.zip")
name,= [n[5:] for n in z.namelist() if n.startswith("tree/") and "🎞️raster-reservation-and-producer/🦀️.rs" in n]
parent="🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🦀️.rs"
original={name:z.read("tree/"+name).decode(),parent:(root/parent).read_text()}
files=original.copy()
a="//#endregion 🧩️PagedRasterProducer"; assert files[name].count(a)==1
files[name]=files[name].replace(a,(ticket/"prepared-raster-finalization-dec13.rs").read_text()+"\n"+a,1)
a="    PreparedRasterReservation,"
assert files[parent].count(a)==1
files[parent]=files[parent].replace(a,"    PreparedRasterReservation, PreparedRasterFinalize, PreparedRasterFinalizeStep,",1)
patch=[]
for n in (name,parent):
 patch.extend(difflib.unified_diff(original[n].splitlines(True),files[n].splitlines(True),fromfile="a/"+n,tofile="b/"+n))
(ticket/"prepared-raster-finalization-dec13.guarded.patch").write_text("".join(patch))
(ticket/"🗑️generated/prepared-raster-finalization-parse.rs").write_text(files[name])
print("guarded",len(files),"paths")
