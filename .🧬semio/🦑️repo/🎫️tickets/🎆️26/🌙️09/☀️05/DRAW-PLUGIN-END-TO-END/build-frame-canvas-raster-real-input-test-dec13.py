from pathlib import Path
import runpy
ticket=Path(__file__).parent
g=ticket/"🗑️generated"
for name in ("build-canvas-raster-conversion-real-test-dec13.py", "build-prepared-raster-metadata-page-test-dec13.py"):
 runpy.run_path(str(ticket/name))
base=(g/"prepared-raster-metadata-page-test-entry.rs").read_text()
i=base.index("mod metadata {")
j=base.index("#[path=",i)
module=base[i:j]+"}\n"
module=module.replace("mod metadata {", "mod semio_ui_prepared {\n pub use super::real_prepared::*;").replace("use real_prepared::PreparedRasterProducer;","")
s=(g/"canvas-raster-conversion-real-test-entry.rs").read_text()
s="extern crate semio_ui_prepared as real_prepared;\n"+module+s
owner=str((ticket/"canvas-raster-conversion-admitted-dec13.rs").resolve())
child=str((ticket/"frame-canvas-raster-conversion-dec13.rs").resolve())
a='mod conversion { use super::*; include!("'+owner+'"); }'
b='mod conversion { use super::*; include!("'+owner+'"); include!("'+child+'"); }'
assert s.count(a)==1
s=s.replace(a,b)
s+='\n#[path="'+str((ticket/"frame-canvas-raster-real-input-test-dec13.rs").resolve())+'"] mod frame_tests;\n'
(g/"frame-canvas-raster-real-input-test-entry.rs").write_text(s)
print("Prepared exact fixed-list and Canvas conversion harness")
