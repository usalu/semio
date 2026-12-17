from pathlib import Path
import difflib
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).parent
g=ticket/"🗑️generated"
binary="🧰️framework/🔨️modules/🚪️io/🔢️binary/📥️source/🦀️.rs"
image="🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🦀️.rs"
original={binary:(g/"binary-source-one-effect-dec13.rs").read_text(),image:(g/"image-decode-bounded-turn-dec13.rs").read_text()}
files=original.copy()
def replace(n,a,b):
 s=files[n];assert s.count(a)==1,(n,a,s.count(a));files[n]=s.replace(a,b,1)
a='if self.total_bytes!=0 && actual.is_some(){return Err(invalid("Binary source allocation marker occupied"));}if self.total_bytes!=0{*actual=Some(0);}let reserved=self.binary.try_reserve_exact(self.total_bytes);if self.total_bytes!=0{*actual=Some(self.binary.capacity());}reserved.map_err(|_|invalid("Encoded source allocation refused"))?;'
b='if self.binary.capacity()<self.total_bytes{if actual.is_some(){return Err(invalid("Binary source allocation marker occupied"));}*actual=Some(0);let reserved=self.binary.try_reserve_exact(self.total_bytes);*actual=Some(self.binary.capacity());reserved.map_err(|_|invalid("Encoded source allocation refused"))?;}'
replace(binary,a,b)
replace(binary,'self.phase=="validate"&&self.at==self.source_length&&self.quad_at==0{self.total_bytes}','self.phase=="validate"&&self.at==self.source_length&&self.quad_at==0&&self.binary.capacity()<self.total_bytes{self.total_bytes}')
replace(binary,'let allocating = self.phase == "validate" && self.at == self.source_length && self.total_bytes != 0;','let allocating = self.phase == "validate" && self.at == self.source_length && self.binary.capacity() < self.total_bytes;')
a=" pub fn cancel(&mut self){self.cancelled=true;}"
replace(binary,a,(ticket/"binary-source-preallocated-bound-dec13.rs").read_text()+"\n"+a)
replace(image,"use semio_framework_io_binary_source::{BinarySourceInput,BinarySourceJob,BinarySourceProgress};", "use semio_framework_io_binary_source::{BinarySourceInput,BinarySourceJob,BinarySourceProgress};\npub use semio_framework_io_binary_source::{BinarySourceStorage, BinarySourceStorageRequest};")
a="    /// ⏱️ Quotes one source or PNG action without activating the unaccounted JPEG route."
replace(image,a,(ticket/"image-decode-preallocated-bound-dec13.rs").read_text()+"\n"+a)
files[binary]+="\n"+(ticket/"binary-source-storage-bound-worker-dec13.rs").read_text()+"\n"+(ticket/"binary-source-storage-bound-mailbox-dec13.rs").read_text()+"\n"
patch=[]
for n in (binary,image):patch.extend(difflib.unified_diff(original[n].splitlines(True),files[n].splitlines(True),fromfile="a/"+n,tofile="b/"+n))
(ticket/"binary-source-preallocated-bound-dec13.guarded.patch").write_text("".join(patch))
(g/"binary-source-preallocated-bound-candidate.rs").write_text(files[binary])
(g/"image-decode-preallocated-bound-candidate.rs").write_text(files[image])
print("guarded",len(files),"paths")
