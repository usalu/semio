"""🔮️ Oracle of the annotation/form/resource sweep (pymupdf + pypdf): `<mode> <pdf> <present|absent>`; renders every page, asserts structure, exits nonzero on any mismatch."""
import sys, re, pymupdf
from pypdf import PdfReader
from pypdf.generic import NameObject

mode, path = sys.argv[1], sys.argv[2]
state = sys.argv[3] if len(sys.argv) > 3 else "present"
doc = pymupdf.open(path)
for page in doc: page.get_pixmap(dpi=40)
reader = PdfReader(path)
present = state == "present"
def ok(cond, message):
    if not cond: print("FAIL", message); raise SystemExit(1)
    print("ok", message)
def annots(index=0):
    return [a.get_object() for a in reader.pages[index].get("/Annots", [])]
def close(values, expected):
    return len(values) == len(expected) and all(abs(float(a) - b) < 0.01 for a, b in zip(values, expected))
def res(page=0):
    return reader.pages[page]["/Resources"].get_object()
def stream_text(obj):
    return obj.get_object().get_data().decode("latin1")

if mode == "create":
    page = doc[0]
    kinds = [a.type[1] for a in page.annots()]
    for need in ["Text", "Highlight", "Underline", "StrikeOut", "Squiggly", "Ink"]: ok(kinds.count(need) >= 1, f"{need} annotation present")
    links = page.get_links()
    ok(any(l.get("uri") == "https://example.test/rail" for l in links), "URI link")
    ok(any(l.get("kind") == pymupdf.LINK_GOTO and l.get("page") == 1 and l.get("from") != pymupdf.Rect(72, 600, 200, 620) for l in links) or any(l.get("kind") == 4 for l in links), "page link to page 2")
    by = {a.info.get("content"): a for a in page.annots()}
    raw_notes = [a for a in annots() if a.get("/Contents") == "Rail note"]
    raw_highlights = [a for a in annots() if a.get("/Contents") == "Rail hl"]
    ok(len(raw_notes) == 1 and close(raw_notes[0].get("/C", []), [0, 0, 0]) and close(by["Rail note"].colors.get("stroke") or [], [0, 0, 0]), "both readers keep the black note colour (0,0,0 is a colour, not the default)")
    ok(len(raw_highlights) == 1 and close(raw_highlights[0].get("/C", []), [1, 1, 0]) and close(by["Rail hl"].colors.get("stroke") or [], [1, 1, 0]), "both readers keep the highlight default yellow")
    ok(len(by["Rail hl"].vertices) == 4, "highlight quad points")
    ink = [a for a in page.annots() if a.type[1] == "Ink"][0]
    ok(len(ink.vertices) == 2 and len(ink.vertices[0]) == 2, "ink strokes")
    sub = {a["/Subtype"]: a for a in annots()}
    ok("/InkList" in sub["/Ink"], "InkList raw")
    ok("/QuadPoints" in sub["/Squiggly"], "QuadPoints raw squiggly")
elif mode == "de":
    ok(any(a.info.get("content") == "Deutsche Notiz" for a in doc[0].annots()), "German note content in file")
elif mode == "optional":
    note = [a for a in annots() if a["/Subtype"] == "/Text"][0]
    ok(note.get("/T") == "Only Title", "title committed without any number argument")
elif mode == "pane":
    kinds = [a["/Subtype"] for a in annots()]
    for need in ["/Text", "/Highlight", "/Underline", "/StrikeOut", "/Squiggly", "/Ink", "/Link"]: ok(need in kinds, f"Object pane authored {need}")
    ink = [annotation for annotation in annots() if annotation["/Subtype"] == "/Ink"]
    ok(any(close(annotation.get("/C", []), [0, 0, 0]) for annotation in ink), "authored freehand stroke has the default black color")
    rendered_page = doc[0]
    ok(any(a.type[1] == "Ink" and close(a.colors.get("stroke") or [], [0, 0, 0]) for a in rendered_page.annots()), "MuPDF reads the same black ink")
    ok(sum(k == "/Text" for k in kinds) >= 2 and sum(k == "/Link" for k in kinds) >= 2, "button and link field each added one")
    if present: 
        texts = [a for a in annots() if a["/Subtype"] == "/Text" and a.get("/Contents") == "Pane note"]
        ok(len(texts) == 1 and close(texts[0]["/Rect"], [120, 620, 144, 644]), "Object pane Text and X/Y/W/H fields committed")
        page = doc[0]
        ok(any(a.info.get("content") == "Pane note" for a in page.annots()), "MuPDF reads the edited note")
        ok(any(link.get("uri") == "https://example.test/pane" for link in page.get_links()), "MuPDF resolves the authored link")
elif mode == "annot":
    a = annots()
    sub = lambda t: [x for x in a if x["/Subtype"] == t]
    note, hl, square = sub("/Text")[0], sub("/Highlight")[0], sub("/Square")[0]
    links = sub("/Link")
    if present:
        ok(note["/Contents"] == "Edited note" and close(note["/Rect"], [500, 640, 530, 670]), "set-annotation contents and rect")
        ok(note.get("/T") == "Reviewer Two", "set-annotation-markup title")
        ok(abs(float(note["/CA"]) - 0.5) < 0.01, "set-annotation-markup opacity /CA")
        ok("/AP" not in note, "set-annotation-appearance cleared /AP")
        ok(close(hl["/C"], [1, 0, 0]), "set-annotation-style colour")
        ok(hl.get("/NM") == "hl-1", "set-annotation-style name /NM")
        ok(square["/BS"]["/W"] == 4, "set-annotation-border width")
        ok(len(sub("/FreeText")) == 0, "delete removed the free text annotation")
        ok(any("/A" in l and l["/A"].get("/URI") == "https://example.test/kind" for l in links), "set-annotation-kind link URI")
    else:
        ok(note["/Contents"] == "Note body" and "/AP" in note and "/T" not in note, "note back to original")
        ok(close(hl["/C"], [1, 1, 0]) and hl.get("/NM") == "fitz-A1", "highlight back to original")
        ok(square["/BS"]["/W"] == 1, "square border back to 1")
        ok(len(sub("/FreeText")) == 1, "free text back")
        ok(not any("/A" in l and "kind" in str(l["/A"].get("/URI")) for l in links), "link URI undone")
elif mode == "font-reference":
    from hashlib import sha256
    fonts = res()["/Font"]
    declared = reader.trailer["/Root"]["/Pages"].get("/Resources")
    document_fonts = declared.get_object()["/Font"] if declared and "/Font" in declared.get_object() else {}
    source_font = fonts.get("/SourceTT") or document_fonts.get("/SourceTT")
    ok(source_font is not None, "original font remains declared")
    source = source_font.get_object()["/FontDescriptor"]["/FontFile2"].get_data()
    ok(sha256(source).hexdigest() == "13ef0dcca753a00ae345d1ae3aae7dba3f533b38b1632710737fd8956f643f4c", "original TrueType program retained")
    target = fonts["/helv"]
    if present:
        ok(target["/Subtype"] == "/TrueType" and target["/FontDescriptor"]["/FontFile2"].get_data() == source, "target embeds the exact declared font program")
        target_xref = next(font[0] for font in doc[0].get_fonts() if font[4] == "helv")
        ok(doc.extract_font(target_xref)[3] == source, "MuPDF extracts the same program from the target")
    else:
        ok(target["/Subtype"] == "/Type1" and "/FontDescriptor" not in target, "original unembedded Helvetica restored")
elif mode == "forms":
    fields = {str(f.get_object().get("/T")): f.get_object() for f in reader.trailer["/Root"]["/AcroForm"]["/Fields"]}
    widgets = {w.field_name: w for w in doc[1].widgets()}
    if present:
        for name in ["city", "pick", "push"]: ok(name in fields, f"set-form-field created {name}")
        ok(fields["city"].get("/V") == "Bern" and fields["city"]["/FT"] == "/Tx", "city text value")
        ok(fields["pick"]["/FT"] == "/Ch" and fields["push"]["/FT"] == "/Btn", "choice and button kinds")
        ok(fields["name"]["/V"] == "Grace", "fill-form-field text /V")
        ap = doc.xref_get_key(widgets["name"].xref, "AP/N")
        ok(ap[0] == "xref" and "Grace" in doc.xref_stream(int(ap[1].split()[0])).decode("latin1"), f"text widget appearance regenerated with Grace ({ap})")
        ok(fields["agree"]["/V"] == "/Yes" and widgets["agree"].field_value in ("Yes", True), "fill-form-field checkbox on")
        ok(fields["country"]["/V"] == "DE" and widgets["country"].field_value == "DE", "fill-form-field combo DE")
        ok([[str(x) for x in o] for o in fields["country"]["/Opt"]][1] == ["DE", "Germany"], f"set-field-data options {fields['country']['/Opt']}")
        ok(fields["name"]["/MaxLen"] == 10, "set-field-data maxLength")
        form = reader.trailer["/Root"]["/AcroForm"]
        ok(form["/DA"] == "/Helv 12 Tf 0 g" and form["/Q"] == 1, "set-form-settings DA and Q")
    else:
        ok("city" not in fields and fields["name"]["/V"] == "Ada" and fields["country"]["/V"] == "CH" and fields["agree"]["/V"] in ("/Off", None), "form fields back to original")
        ok("/DA" not in reader.trailer["/Root"]["/AcroForm"], "DA undone")
elif mode in ("res", "state", "glyph", "mesh"):
    page = reader.pages[0]
    r = res()
    if mode == "res":
        outline = reader.trailer["/Root"]["/Outlines"]["/First"].get_object()
        image = r["/XObject"]["/fzImg0"].get_object()
        ocg = reader.trailer["/Root"]["/OCProperties"]["/OCGs"][0].get_object()
        if present:
            ok(outline.get("/F") == 2, "outline bold")
            ok(image.get("/Interpolate") == True and list(image.get("/Mask", [])) == [0, 0], "image interpolate + colorKey mask")
            font = r["/Font"]["/helv"].get_object()
            ok("/FirstChar" in font and list(font["/Widths"])[:2] == [500, 500] and font["/FirstChar"] == 32, "font metrics FirstChar/Widths")
            ok(float(font["/FontDescriptor"]["/ItalicAngle"]) == -12.0, "font descriptor italic angle")
            ok(str(ocg["/Name"]) == "Renamed Layer", "set-optional-content name")
            ok("/OFF" in reader.trailer["/Root"]["/OCProperties"]["/D"] and ocg.indirect_reference in list(reader.trailer["/Root"]["/OCProperties"]["/D"]["/OFF"]), "set-optional-content off")
            ok("/Group" in page and str(page["/Group"].get("/CS")) == "/DeviceRGB", "set-page-extra group")
            ok(page.get("/Marker") == "/Yes" or str(page.get("/Marker")) == "/Yes", "set-page-extra entry")
        else:
            ok(outline.get("/F", 0) == 0 and "/Interpolate" not in image and "/Mask" not in image and str(ocg["/Name"]) == "Layer One", "resources back to original")
    elif mode == "state":
        gs, pat, cs, props = r.get("/ExtGState", {}), r.get("/Pattern", {}), r.get("/ColorSpace", {}), r.get("/Properties", {})
        print("page resources:", {k: list(v.keys()) for k, v in r.items() if hasattr(v, "keys")})
        pages_ref = reader.trailer["/Root"].raw_get("/Pages")
        root_resources = pages_ref.get_object().get("/Resources")
        root_resources = root_resources.get_object() if root_resources is not None else {}
        for category, name in [("ExtGState", "GSnew"), ("Pattern", "Pnew"), ("ColorSpace", "CSnew"), ("Properties", "MCnew")]:
            table = root_resources.get("/" + category)
            table = table.get_object() if table is not None else {}
            by_pypdf = "/" + name in table
            by_mupdf = doc.xref_get_key(pages_ref.idnum, f"Resources/{category}/{name}")[0] != "null"
            ok(by_pypdf == present and by_mupdf == present, f"{name} root resource {state} in pypdf and MuPDF")
        if present:
            g = gs["/GS0"].get_object()
            ok(abs(float(g["/ca"]) - 0.5) < .01 and abs(float(g["/CA"]) - 0.25) < .01 and "Multiply" in str(g["/BM"]) and g.get("/LC") == 1, "GS0 alpha, blend, cap")
            ok(float(pat["/P0"].get_object()["/BBox"][2]) == 20.0, "pattern P0 bbox")
            ok(str(cs["/CS0"].get_object() if not isinstance(cs["/CS0"].get_object(), list) else cs["/CS0"].get_object()[0]) in ("/DeviceRGB",) or "DeviceRGB" in str(cs["/CS0"]), "CS0 device RGB")
            ok(props["/MC0"].get_object().get("/Lang") == "/en" or "Lang" in str(props["/MC0"].get_object()), "MC0 Lang")
        else:
            g = gs["/GS0"].get_object()
            ok(float(g.get("/ca", 1)) == 1 and "/BM" not in g and "/LC" not in g, "GS0 back to original")
    elif mode == "glyph":
        font = r["/Font"]["/T3"].get_object()
        ok(font["/Subtype"] == "/Type3", "Type3 font kept")
        cp = font["/CharProcs"]
        if present: ok("600" in stream_text(cp["/sq"]), f"set-glyph charproc rewritten: {stream_text(cp['/sq'])[:80]!r}")
        else: ok("750" in stream_text(cp["/sq"]), "charproc original")
    elif mode == "mesh":
        sh = r["/Shading"]["/Sh0"].get_object()
        ok(sh["/ShadingType"] == 4, "mesh shading kept")
        expected = ([10, 590, 20, 750] if present else [0, 612, 0, 792]) + [0, 1, 0, 1, 0, 1]
        ok(close(sh["/Decode"], expected), f"mesh decode matches {expected}")
print("ORACLE OK", mode, state)
