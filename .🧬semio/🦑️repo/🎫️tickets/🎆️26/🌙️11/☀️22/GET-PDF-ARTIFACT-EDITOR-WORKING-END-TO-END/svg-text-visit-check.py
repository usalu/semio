import pathlib
import subprocess
import sys
import xml.etree.ElementTree as ET

ticket = pathlib.Path(__file__).parent
live = pathlib.Path(sys.argv[1]).read_text()
mode = sys.argv[2]
scratch = ticket / '🗑️generated' / 'svg-text-visit'
scratch.mkdir(exist_ok=True)
baseline_path = scratch / 'baseline.rs'

def piece(source, first, beyond):
    start = source.index(first)
    return source[start:source.index(beyond, start)]

def extract(source):
    walk = piece(source, "struct PageTexts", "fn page_text_fragments(")
    buffer = piece(source, "#[derive(Default)]\nstruct SvgBuffer", "fn svg_stroke_dash(")
    overlay = piece(source, "fn text_overlay(", "fn number(")
    return buffer + walk + overlay

def stage(source):
    start=source.index("impl<'s> PageTexts")
    beyond=source.index("fn page_text_fragments(",start)
    walk=(ticket/'svg-text-visit-walk.rs').read_text()
    source=source[:start]+walk+"\n"+source[beyond:]
    start=source.index("fn text_overlay(")
    beyond=source.index("struct EscapedSvgText",start)
    return source[:start]+(ticket/'svg-text-visit-writer.rs').read_text()+"\n"+source[beyond:]

if mode == '--capture':
    baseline_path.write_text(extract(live))
    sys.exit(0)
if mode == '--staged':
    live=stage(live)
    (scratch/'staged.rs').write_text(live)
elif mode!='--live':
    raise ValueError(mode)

base=baseline_path.read_text().replace("fn text_overlay(","pub fn text_overlay(",1)
probe=(ticket/'svg-text-visit-probe.rs').read_text()
path=scratch/'proof.rs'
path.write_text(probe+'\nmod old {use super::*;\n'+base+'\n}\n'+extract(live))
wasi='--wasi' in sys.argv
output=scratch/('proof.wasm' if wasi else ('proof.exe' if sys.platform=='win32' else 'proof'))
command=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings','-C','opt-level=1',str(path),'-o',str(output)]
if wasi:
    command.extend(['--target','wasm32-wasip2'])
subprocess.run(command,check=True)
runner=['node','node_modules/@bytecodealliance/jco/dist/jco.js','run',str(output),'--jco-dir',str(scratch/'jco')] if wasi else [str(output)]
result=subprocess.run(runner,check=True,text=True,capture_output=True)
rows=result.stdout.strip().splitlines()
print(rows[0])
root=ET.fromstring(rows[1])
assert [child.text for child in root]==["CAFÉ & <A>","form Ω","nested","last"]
assert all(child.tag=="text" and child.get("fill-opacity")=="0" for child in root)
print("Independent XML parser verified visible nested form order and selectable text.")
