"""🗂️ Writes assign.json and assign.md: the never-started rows of the five waves of 26/11/22 plus the 22 HVAC rows named here."""
import json, pathlib, re

HERE = pathlib.Path(__file__).parent
WAVES = HERE.parents[2] / "🌙️11" / "☀️22"
CATALOG = HERE.parents[6] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
FOLDERS = {"furniture": "🛋️furniture", "objects": "🪑️objects", "components": "🧱️components", "appliances": "🔌️appliances"}
SOURCES = [
    ("reclaimed-components", "RECLAIMED-BUILDING-COMPONENTS-STAFFAGE-COLLECTION", range(23, 41)),
    ("used-household-objects", "USED-HOUSEHOLD-OBJECTS-STAFFAGE-COLLECTION", range(36, 41)),
    ("used-park-objects", "USED-PARK-OBJECTS-STAFFAGE-COLLECTION", range(30, 41)),
    ("used-instruments", "USED-MUSICAL-INSTRUMENTS-STAFFAGE-COLLECTION", range(22, 41)),
]
HVAC = [
    ("used-air-handling-unit", "Used Modular Air Handling Unit", "Gebrauchtes modulares Lüftungsgerät", "Two dismantled sections of a central air handling unit for 5000 m³/h, about 2.4 × 1.0 × 1.0 m together: aluminium frame with 50 mm sandwich panels, bag filter section and plug-fan section with inspection doors and handles, sawn flexible connectors, dented panel, on base frames and bearers; lifted by a forklift, reinstalled and coupled with the fan running; door opening clip."),
    ("used-spiral-duct-bundle", "Used Spiral Duct Bundle", "Gebrauchtes Wickelfalzrohrbündel", "Galvanised spiral ducts DN 160, DN 250 and DN 315, 3 m lengths, with a bend, a tee and two sleeves, sealing-tape remnants, dents and white rust, strapped in a pyramid on bearers with wedges; one run reinstalled on ring hangers with supply air flowing."),
    ("used-rectangular-duct-stack", "Used Rectangular Duct Stack", "Gebrauchter Luftkanalstapel", "Galvanised sheet-steel ducts 600 × 300 mm, 1.5 m lengths, with cross-breaking, corner-flange frames, one bend with guide vanes and one reducer, sealant remnants, stacked on a pallet; two sections reinstalled on threaded rods and channel rails."),
    ("used-roof-exhaust-fan", "Used Roof Exhaust Fan", "Gebrauchter Dachventilator", "Horizontal-discharge roof fan about 0.75 m across and 0.5 m high for 3000 m³/h: aluminium cowl, backward-curved impeller, bird guard, isolator switch, base plate with cut screws, on a pallet with a strap; reinstalled on an insulated roof curb with warm exhaust air; impeller spin clip."),
    ("used-mvhr-wall-unit", "Used Residential Heat Recovery Unit", "Gebrauchtes Wohnraumlüftungsgerät", "Wall-hung ventilation unit with counterflow heat exchanger for 250 m³/h, 0.75 × 0.85 × 0.55 m, four DN 160 spigots with cut duct stubs, removed front cover beside it, grey filters, condensate trap, on a pallet; reinstalled on its wall bracket running; filter pulled clip."),
    ("used-swirl-diffuser-crate", "Used Swirl Diffusers in a Mesh Crate", "Gebrauchte Drallauslässe in der Gitterbox", "Ten square swirl diffusers 600 × 600 mm with adjustable black blades and plenum boxes with DN 200 spigots, dust traces, stacked in a mesh box pallet 1.2 × 0.8 m; one reinstalled flush in a ceiling grid blowing a cool swirl jet."),
    ("used-fire-dampers", "Used Fire Dampers", "Gebrauchte Brandschutzklappen", "Three rectangular fire dampers 400 × 300 × 500 mm with calcium-silicate blade, spring-return actuator, fusible link and mortar remnants on the casing, on a pallet with spacers; one reinstalled in a solid wall section with air flowing; blade closing clip."),
    ("used-splitter-silencer", "Used Splitter Silencer", "Gebrauchter Kulissenschalldämpfer", "Duct silencer 1.0 × 0.8 × 1.25 m with four mineral-wool splitters behind fleece and perforated sheet, corner-flange frames, torn fleece, lifting lugs, on bearers; one splitter pulled out; reinstalled hanging in a duct run."),
    ("used-ceiling-cassette-fan-coil", "Used Ceiling Cassette Fan Coil", "Gebrauchter Kassetten-Klimakonvektor", "Four-way ceiling cassette 840 × 840 × 290 mm with yellowed 950 mm grille panel laid beside it, copper coil stubs crimped, condensate pump, hanging lugs, upside down on foam on a pallet; reinstalled in a ceiling cooling with four air jets; louvre swing clip."),
    ("used-active-chilled-beam", "Used Active Chilled Beam", "Gebrauchter aktiver Kühlbalken", "Active chilled beam 3.0 × 0.6 × 0.21 m with perforated white front plate hinged open, coil with copper-aluminium fins, primary-air spigot DN 125, cut suspension rods, two stacked on bearers with foam; reinstalled below a slab inducing cool air."),
    ("used-split-outdoor-unit", "Used Split Air Conditioner Outdoor Unit", "Gebrauchtes Split-Außengerät", "Outdoor unit 3.5 kW cooling 0.80 × 0.55 × 0.29 m with one axial fan, bent fins at the back, flare valves with caps, sun-bleached casing, wall brackets with cut anchors beside it, on a small pallet; reinstalled on its brackets running with a warm jet; fan clip."),
    ("used-dry-cooler", "Used Flat-Bed Dry Cooler", "Gebrauchter Tisch-Rückkühler", "Horizontal two-fan dry cooler for 60 kW, 2.6 × 1.1 × 1.1 m, on four legs, with EC axial fans under guard grilles, copper-aluminium coil with blanked flanged headers, hail-bent fins, on bearers; lifted on four slings; reinstalled on a flat roof with warm air rising; fan clip."),
    ("used-air-cooled-chiller", "Used Air-Cooled Scroll Chiller", "Gebrauchter luftgekühlter Scroll-Kaltwassersatz", "Packaged chiller 50 kW cooling, 2.0 × 1.0 × 1.7 m, two top fans, V-shaped coils behind grilles, open service panel showing two scroll compressors and the plate evaporator, refrigerant recovered, capped water stubs, on its base rails; crane lift; reinstalled on spring isolators running."),
    ("used-cooling-tower", "Used Open Cooling Tower", "Gebrauchter offener Kühlturm", "Small induced-draught cooling tower, square 1.3 × 1.3 × 2.4 m, GRP casing, top axial fan with guard, corrugated film fill, spray pipe, drift eliminator, limescale at the louvres and basin, on bearers with the fan ring taken off; reinstalled with wet plume and running water."),
    ("used-refrigerant-cylinders", "Used Refrigerant Recovery Cylinders", "Gebrauchte Kältemittel-Recyclingflaschen", "Six steel recovery cylinders 27 l and 12 l with valve guards, two-way valves, scuffed grey paint with yellow shoulders, hydrostatic test stamps and a recovery scale, chained in a steel bottle pallet; one carried by the guard; one in use on the scale with hoses at a recovery machine."),
    ("used-gasketed-plate-exchanger", "Used Gasketed Plate Heat Exchanger", "Gebrauchter geschraubter Plattenwärmeübertrager", "Gasketed plate heat exchanger 250 kW, 0.48 × 1.10 × 0.90 m: painted carbon-steel frame plates, carrying bar, forty stainless herringbone plates, tie bolts, four DN 65 flanged ports with blanks, scale traces, on bearers; plate pack opened for cleaning; reinstalled with hot primary and warm secondary side."),
    ("used-dhw-cylinder", "Used Hot Water Storage Cylinder", "Gebrauchter Trinkwasserspeicher", "Enamelled 300 l hot water cylinder Ø 0.60 × 1.75 m with foam jacket and sheet casing, inspection flange opened with the spent magnesium anode beside it, capped coil connections, thermometer, limescale, upright strapped on a pallet; tilted on a hand truck; reinstalled charged and stratified at 60 °C."),
    ("used-solar-collector-pallet", "Used Solar Thermal Collector Pallet", "Palette gebrauchter Solarkollektoren", "Six flat-plate collectors 2.05 × 1.15 × 0.09 m with selective absorber behind solar glass, aluminium frames, capped headers, one with a fogged pane, standing on edge in a timber transport frame; one lifted by two people; two reinstalled at 45° on roof rails heating up in the sun."),
    ("used-control-cabinet", "Used Building Automation Control Cabinet", "Gebrauchter MSR-Schaltschrank", "Floor-standing control cabinet 0.80 × 0.30 × 1.80 m plus 0.10 m plinth in light grey sheet steel, door with touch panel, indicator lamps, isolator and label holes, inside DIN rails with controllers, breakers, transformer, terminal rows and cut cables, on a pallet; reinstalled energised; door opening clip."),
    ("used-motorised-valve-crate", "Used Motorised Valves in a Crate", "Gebrauchte Motorregelventile in der Kiste", "Eight three-way mixing valves DN 25 to DN 50 and two flanged two-way valves with actuators, hand levers, hemp remnants on the threads and cut signal cables, bedded in a slatted timber crate on a pallet; one held in two hands; one reinstalled in an insulated pipe loop mixing hot and cool water; stem stroke clip."),
    ("used-hall-unit-heater", "Used Hall Unit Heater", "Gebrauchter Hallen-Lufterhitzer", "Wall-mounted water-fed unit heater 25 kW, 0.62 × 0.62 × 0.35 m, axial fan with guard at the back, copper-aluminium coil, adjustable louvres in front, soot-stained hammer-finish casing, swivel bracket, on a pallet; reinstalled 3 m up on a column blowing warm air; louvre clip."),
    ("used-stainless-flue-sections", "Used Stainless Steel Flue Sections", "Gebrauchte Edelstahl-Schornsteinelemente", "Double-wall insulated stainless chimney elements DN 150/210: five 1.0 m pipes, a cleaning tee, a 45° bend, a rain cap, wall brackets and locking bands, heat tint at the joints, stacked in cradles on a pallet; reinstalled as a 6 m wall-mounted flue with a warm plume."),
]
rows = []
for collection, wave, numbers in SOURCES:
    for line in (WAVES / wave / "assign.md").read_text().splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if not re.fullmatch(r"\d+", cells[0]) or int(cells[0]) not in numbers:
            continue
        category = cells[2] if len(cells) == 5 else "components"
        title, subject = cells[-2], cells[-1]
        en, de = title.split(" / ")
        rows.append((collection, wave, cells[1], category, en, de, subject))
rows += [("used-hvac-components", "USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION", slug, "components", en, de, subject) for slug, en, de, subject in HVAC]
out = [dict(row=i + 1, slug=s, category=c, folder=FOLDERS[c], collection=k, wave=w, title=dict(en=en, de=de), subject=t) for i, (k, w, s, c, en, de, t) in enumerate(rows)]
assert len({r["slug"] for r in out}) == len(out)
(HERE / "assign.json").write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")
md = ["# Assignments: Used and Reclaimed Completion", "", "One author per row. The subject line is the minimum; the author researches the real product type and fixes every number in the reference table of the report.", "", "| # | slug | category | collection | title en / de | subject |", "|---|---|---|---|---|---|"]
md += [f"| {r['row']:02d} | {r['slug']} | {r['category']} | {r['collection']} | {r['title']['en']} / {r['title']['de']} | {r['subject']} |" for r in out]
(HERE / "assign.md").write_text("\n".join(md) + "\n")
print(len(out), {k: sum(r["collection"] == k for r in out) for k in {r["collection"] for r in out}}, [r["slug"] for r in out if (CATALOG / r["folder"] / r["slug"]).exists()])
