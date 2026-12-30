from pathlib import Path
import subprocess,sys,tempfile
p=Path(__file__).parent
s=(p/"png-cold-adam7-contiguous-strict.py").read_text();scope={"__file__":str(p/"png-cold-adam7-contiguous-strict.py")};exec(s[:s.index("if sys.argv[1:]==[\"--prepare\"]:")],scope)
inner=scope["scope"];inner["scan"]=scope["new_scan"];inner["pixel_deflate"]=scope["new_deflate"]
code=inner["setup"](True).replace("mod adam7_cold_owner_tests {", "mod adam7_cold_owner_tests {\n    use super::*;")
scan=inner["scan"];anchor="    #[test]\n    fn cold_adam7_moves_its_raster_and_streamed_rows_stay_queued()"
law=(p/"🗑️generated/focused-law.rs").read_text();assert anchor in code;code=code.replace(anchor,law+"\n"+anchor,1)
chunks=inner["chunks"];checks=inner["checksums"];extract=inner["extract"]
extra="\n".join(extract(chunks,"fn",n+"(") for n in ("write_chunk","begin_chunk","finish_chunk"))+"\n"+extract(checks,"fn","crc32(")+"\n"
code=code.replace("type PngChunk<",extra+"type PngChunk<",1)
with tempfile.TemporaryDirectory(dir=p/"🗑️generated",prefix="png-strict-law-") as d:
 rs=Path(d)/"law.rs";exe=Path(d)/"law";rs.write_text(code)
 subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings","--test",str(rs),"-o",str(exe)],check=True)
 subprocess.run([str(exe),"cold_adam7_accepts_padding_and_rejects_surplus_deflate_bytes","--nocapture"],check=True)
