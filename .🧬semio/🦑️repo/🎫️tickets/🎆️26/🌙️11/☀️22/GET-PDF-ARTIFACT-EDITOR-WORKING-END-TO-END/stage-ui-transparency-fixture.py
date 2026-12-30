"""Adds the transparency cases to the staged paint fidelity fixture, every probe colour read from MuPDF."""
import json, pathlib, pymupdf

ticket = pathlib.Path(__file__).resolve().parent
fixture = next(ticket.glob("STAGE-UI/tree/**/🧪️paint-fidelity.json"))

def pdf(case):
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
               f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {case['page'][0]} {case['page'][1]}] /Contents 4 0 R /Resources << {case['resources']} >> >>",
               f"<< /Length {len(case['content'])} >>\nstream\n{case['content']}\nendstream"]
    for entry in case["objects"]:
        stream = entry.get("stream")
        objects.append(entry["dict"] if stream is None else f"{entry['dict'][:-2]}/Length {len(stream)} >>\nstream\n{stream}\nendstream")
    body, offsets = b"%PDF-1.7\n", []
    for number, text in enumerate(objects, 1):
        offsets.append(len(body))
        body += f"{number} 0 obj\n{text}\nendobj\n".encode()
    xref = len(body)
    body += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode()
    body += "".join(f"{offset:010d} 00000 n \n" for offset in offsets).encode()
    return body + f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()

def state(entries):
    return "/ExtGState << /G << /Type /ExtGState " + entries + " >> >>"

base = "0.2 0.4 0.8 rg 0 0 60 60 re f "
over = "/G gs 0.9 0.7 0.1 rg 20 10 60 40 re f"
probes = [[10, 30], [40, 30], [70, 30], [90, 30]]
cases = [("alpha-fill", state("/ca 0.5"), base + over, [])]
cases += [(f"blend-{name.lower()}", state(f"/BM /{name}"), base + over, []) for name in ["Multiply", "Screen", "Darken", "Lighten", "Difference", "Exclusion", "Overlay", "HardLight"]]
cases += [("alpha-stroke", state("/CA 0.25"), base + "/G gs 1 0 0 RG 10 w 0 30 m 100 30 l S", []),
          ("alpha-restored", state("/ca 0.3"), base + "q " + over + " Q 0 0 0 rg 85 10 10 40 re f", [])]
group = {"dict": "<< /Type /XObject /Subtype /Form /BBox [0 0 100 60] /Group << /S /Transparency >> /Resources << /ExtGState << /H << /Type /ExtGState /ca 1 >> >> >> >>", "stream": "/H gs 0.9 0.1 0.1 rg 20 10 60 40 re f"}
cases.append(("alpha-on-group", state("/ca 0.4") + " /XObject << /Fm 5 0 R >>", base + "/G gs /Fm Do", [group]))
highlight = {"dict": "<< /Type /XObject /Subtype /Form /BBox [0 0 100 60] /Resources << /ExtGState << /H << /Type /ExtGState /BM /Multiply >> >> >> >>", "stream": "/H gs 1 1 0 rg 10 20 80 20 re f"}
cases.append(("multiply-inside-form", "/XObject << /Fm 5 0 R >>", "0 g 30 25 40 10 re f /Fm Do", [highlight]))

stored = json.loads(fixture.read_text())
stored["cases"] = [case for case in stored["cases"] if case.get("kind") != "transparency"]
for name, resources, content, objects in cases:
    case = {"name": name, "page": [100, 60], "resources": resources, "content": content, "objects": objects, "probes": [], "tolerance": 4, "kind": "transparency"}
    page = pymupdf.open(stream=pdf(case), filetype="pdf")[0]
    pixels = page.get_pixmap(alpha=False, colorspace=pymupdf.csRGB)
    at = probes + ([[50, 30], [15, 30]] if name == "multiply-inside-form" else [])
    case["probes"] = [{"at": point, "rgb": list(pixels.pixel(*point))} for point in at]
    stored["cases"].append(case)
    print(name, [probe["rgb"] for probe in case["probes"]])
fixture.write_text('{"cases":[\n' + ",\n".join(json.dumps(case, ensure_ascii=False, separators=(",", ":")) for case in stored["cases"]) + "\n]}\n")
