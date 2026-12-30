from pathlib import Path
import json, subprocess, sys, tempfile, xml.etree.ElementTree as ET

ticket=Path(__file__).parent
export=(Path(sys.argv[1])/"📤️export/🦀️.rs").read_text()
expected=json.loads((ticket/"svg-overlay-bounded-cases.json").read_text())
baseline=(ticket/"svg-overlay-unbounded.rs").read_text()
candidate=(ticket/"svg-overlay-bounded.rs").read_text()
if "--mounted" in sys.argv:
    if "struct SvgBuffer" in export:
        candidate=candidate.replace("SvgTextBuffer","SvgBuffer").replace("memory to collect the SVG text","memory to collect the SVG output")
    overlay_start = export.index("/// 🫥️ The visible words of page")
    overlay_end = export.index("struct EscapedSvgText", overlay_start)
    buffer_start = export.index("#[derive(Default)]\nstruct SvgBuffer")
    buffer_end = export.find("fn svg_stroke_dash(", buffer_start, overlay_start)
    actual_buffer = export[buffer_start:overlay_start if buffer_end < 0 else buffer_end].strip()
    actual_overlay = export[overlay_start:overlay_end].strip()
    staged_parts = candidate.split("/// 🫥️ The visible words of page", 1)
    assert actual_buffer == staged_parts[0].strip()
    overlay_spec = ((ticket/"svg-text-visit-writer.rs").read_text().strip() if "fn visit_page_texts" in export else ("/// 🫥️ The visible words of page" + staged_parts[1]).strip())
    assert actual_overlay.split("\n", 1)[1] == overlay_spec if overlay_spec.startswith("fn ") else actual_overlay == overlay_spec
    assert "text_overlay(snapshot, page, viewport, self.remaining)?" in export
    candidate = actual_buffer + "\n\n" + actual_overlay + "\n"
else:
    assert baseline in export
baseline=baseline.replace("fn text_overlay(", "fn baseline(", 1)
escaped=export[export.index("struct EscapedSvgText"):export.index("fn number(")]
small=json.dumps(expected["input"],ensure_ascii=False).replace(r"\u0001",r"\u{1}")
driver=(ticket/"svg-overlay-bounded-driver.rs").read_text()
if "struct SvgBuffer" in candidate:
    driver=driver.replace("memory to collect the SVG text","memory to collect the SVG output")
driver=driver.replace("BASE",baseline).replace("NEW",candidate).replace("ESCAPED",escaped).replace("SMALL",small)
with tempfile.TemporaryDirectory(prefix="svg-overlay-bounded-",dir=ticket/"🗑️generated") as d:
    root=Path(d)
    source=root/"test.rs"; source.write_text(driver)
    native=root/("test.exe" if sys.platform=="win32" else "test")
    cmd=["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source)]
    subprocess.run(cmd+["-o",str(native)],check=True)
    native_xml=subprocess.check_output([str(native)],text=True)
    xml=ET.fromstring(native_xml)
    if "--wasi" in sys.argv:
        component=root/"probe.wasm"
        runner=Path("node_modules/@bytecodealliance/jco/dist/jco.js")
        assert runner.is_file()
        generated=root/"jco"; generated.mkdir()
        subprocess.run(cmd+["--target","wasm32-wasip2","-Awarnings","-o",str(component)],check=True,timeout=60)
        actual=subprocess.check_output(["node",str(runner),"run",str(component),"--jco-dir",str(generated)],text=True,timeout=90)
        assert actual==native_xml
    rendered,=xml
    assert rendered.text==expected["visibleText"]
    assert float(rendered.attrib["textLength"])==expected["width"]
    assert float(rendered.attrib["font-size"])==expected["height"]
    assert rendered.attrib["fill-opacity"]=="0"
    subprocess.run(cmd+["-Awarnings","--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(root/"same.rmeta")],check=True)
print("Exact SVG output and XML geometry, limit-before-large-allocation and injected capacity refusal passed", "with actual WASI" if "--wasi" in sys.argv else "")
