import json, re, sys

ANY = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
GEN = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated"
DE = {"Anchor Hole":"Ankerloch","Anchor Length":"Ankerlänge","Anchor Radius":"Ankerradius","Anchor Setter":"Ankersetzer","Band Saw":"Bandsäge","Bar Length":"Schwertlänge","Bed Depth":"Betttiefe","Bed Width":"Bettbreite","Bit Radius":"Bohrerradius","Blade Diameter":"Sägeblattdurchmesser","Blade Length":"Sägebandlänge","Bore Depth":"Bohrtiefe","CNC Router":"CNC-Fräse","Chain Saw":"Kettensäge","Circular Saw":"Kreissäge","Core Drill":"Kernbohrer","Core Length":"Kernlänge","Curve Cut":"Kurvenschnitt","Diamond Saw":"Diamantsäge","Dowel Length":"Dübellänge","Dowel Radius":"Dübelradius","Doweling Jig":"Dübellehre","Drill Press":"Ständerbohrmaschine","Endmill Diameter":"Fräserdurchmesser","Fence Width":"Anschlagbreite","Grind Depth":"Schleiftiefe","Max Cut Depth":"Maximale Schnitttiefe","Max Cut Height":"Maximale Schnitthöhe","Max Drill Depth":"Maximale Bohrtiefe","Max Section":"Maximaler Querschnitt","Min Embedment":"Minimale Einbindetiefe","Min Grind Dimension":"Minimale Schleifabmessung","Min Stock Dimension":"Minimale Rohlingsabmessung","Min Stock Thickness":"Minimale Rohlingsdicke","Pad Diameter":"Schleifscheibendurchmesser","Pocket Depth":"Taschentiefe","Rotary Hammer":"Bohrhammer","Rough Cut":"Grobschnitt","Screw Gun":"Schrauber","Screw Length":"Schraubenlänge","Screw Radius":"Schraubenradius","Stroke Depth":"Hubtiefe","Surface Grinder":"Flächenschleifer","Table Saw":"Tischkreissäge","Throat Depth":"Ausladung","Wall Cut":"Wandschnitt","Wall Saw":"Wandsäge","Wire Cut":"Seilschnitt","Wire Saw":"Seilsäge","Wire Span":"Seilspannweite","Anchor":"Anker","Attach":"Anbauen","Bore":"Bohren","Core":"Kernbohren","Crosscut":"Ablängen","Cut":"Schneiden","Depth":"Tiefe","Dowel":"Dübel","Drill":"Bohren","Grind":"Schleifen","Kerf":"Schnittfuge","Length":"Länge","Pocket":"Tasche","Radius":"Radius","Rip":"Längsschnitt","Screw":"Schrauben"}
QEN = {"width":"width","depth":"depth","height":"height","min-dimension":"smallest dimension","max-dimension":"largest dimension"}
QDE = {"width":"Breite","depth":"Tiefe","height":"Höhe","min-dimension":"kleinste Abmessung","max-dimension":"größte Abmessung"}
RATE = {"cut": (20.0, 600.0), "drill": (15.0, 900.0), "attach": (10.0, 1200.0)}

def text(en): return {"en": en, "de": DE[en]}
def camel(k): return re.sub(r"-(\w)", lambda m: m.group(1).upper(), k)
def label(tok): return tok[1:-1] if tok.startswith('"') else tok
def grid(v):
    step = 0.0001 if v < 0.01 else 0.001
    return step, round(v * 4 / step) * step

def parse(path):
    s = open(path).read()
    seg = s[s.index("workshop=machines=[") : s.index("stock-pose=")]
    machines = []
    for mm in re.finditer(r'\{ id=(\S+) label=("[^"]*"|\S+) icon-id=(\S+) capabilities=\[ (.*?) \] \}(?= \{ id=\S+ label=| \] )', seg, re.S):
        mid, mlabel, micon, body = mm.group(1), label(mm.group(2)), mm.group(3), mm.group(4)
        if mid in ("saw", "drill", "attacher"): continue
        caps = []
        for cm in re.finditer(r'\{ id=(\S+) label=("[^"]*"|\S+) icon-id=(\S+) parameters=\[ (.*?) \]\nrules \{\n(.*?)\}\n(\S+) (.*?) \}(?= \] \}|$| \{ id)', body, re.S):
            cid, clabel, cicon, params, rules, recipe, args = cm.groups()
            clabel = label(clabel)
            parameters = []
            plabels = {}
            for pm in re.finditer(r'\{ id=(\S+) label=("[^"]*"|\S+) value=([\d.]+)m \}', params):
                pid, plabel, v = pm.group(1), label(pm.group(2)), float(pm.group(3))
                step, hi = grid(v)
                plabels[pid] = plabel
                parameters.append({"id": pid, "label": text(plabel), "value": v, "unit": "length", "min": step, "max": round(hi, 6), "step": step})
            outs = []
            for rm in re.finditer(r"  (max|min) quantity=(\S+) parameter=(\S+) margin=\S+", rules):
                kind, q, p = rm.groups()
                pl = plabels[p]
                qn = camel(q)
                en = f"Stock {QEN[q]} exceeds the {pl.lower()}" if kind == "max" else f"Stock {QEN[q]} is below the {pl.lower()}"
                de = f"Werkstück-{QDE[q]} überschreitet {DE[pl]}" if kind == "max" else f"Werkstück-{QDE[q]} unterschreitet {DE[pl]}"
                outs.append({"id": f"{qn}-{p}", "left": {"operand": "stock", "quantity": qn}, "comparison": "atMost" if kind == "max" else "atLeast",
                             "right": {"operand": "parameter", "id": p}, "factor": 1.0, "margin": 0.0, "severity": "error", "message": {"en": en, "de": de}})
            r = {"recipe": camel(recipe)}
            for am in re.finditer(r"(\S+)=(\S+)", args): r[camel(am.group(1))] = am.group(2)
            kind = "cut" if recipe.endswith("cut") else "drill" if "drill" in recipe else "attach"
            caps.append({"id": cid, "label": text(clabel), "description": {"en": f"{clabel} with the {mlabel}", "de": f"{DE[clabel]} mit {DE[mlabel]}"}, "iconId": cicon,
                         "recipe": r, "parameters": parameters, "rules": outs, "duration": {"setupSeconds": RATE[kind][0], "secondsPerCubicMeter": RATE[kind][1]}})
        machines.append({"id": mid, "label": text(mlabel), "description": {"en": f"{mlabel} for {', '.join(c['label']['en'].lower() for c in caps)}", "de": f"{DE[mlabel]} für {', '.join(c['label']['de'] for c in caps)}"}, "iconId": micon, "capabilities": caps})
    return machines

for name, path in [("demo", "🖼️assets/🎬️demo/🗣️.dsl.semio"), ("concrete-forest", "🖼️assets/🌲️concrete-forest/🗣️.dsl.semio")]:
    machines = parse(f"{ANY}/{path}")
    json.dump(machines, open(f"{GEN}/dsl-machines-{name}.json", "w"), ensure_ascii=False, indent=1)
    print(name, [m["id"] for m in machines], sum(len(m["capabilities"]) for m in machines))
