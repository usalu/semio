SUMMARY = T(
    "A used wall-mounted unit heater of a production hall as an HVAC reuse dealer offers it: a hammer-finish sheet-steel casing 0.62 m wide, 0.62 m high and 0.35 m deep, soot-stained around the outlet, with a two-row copper-aluminium heating coil of 25 kW at 80/60 C, six hand-adjustable aluminium louvres in front (one hangs loose) and a 0.45 m axial fan with its motor in a wire guard at the back. The water is drained, the two one-inch stubs are cut and closed with red caps, the motor cable is cut below the terminal box. The heater still hangs in its swivel yoke of 40 mm hollow sections with the drilled column plate and stands on two battens on a Euro pallet. Lifted by a two-leg sling at the upper yoke arm, and reinstalled 3 m up on a hall column it blows 3600 m3/h of air warmed from 15 C to about 36 C down into the hall; the louvres set the throw.",
    "Ein gebrauchter Wand-Lufterhitzer einer Produktionshalle, wie ihn ein Händler für gebrauchte Haustechnik anbietet: ein Stahlblechgehäuse mit Hammerschlaglack, 0,62 m breit, 0,62 m hoch und 0,35 m tief, um den Ausblas verrußt, mit einem zweireihigen Kupfer-Aluminium-Heizregister von 25 kW bei 80/60 C, sechs von Hand verstellbaren Aluminiumlamellen vorne (eine hängt lose) und einem Axialventilator von 0,45 m mit Motor im Drahtschutzkorb hinten. Das Wasser ist abgelassen, die zwei Ein-Zoll-Stutzen sind abgetrennt und mit roten Kappen verschlossen, das Motorkabel ist unter dem Klemmenkasten abgeschnitten. Der Lufterhitzer hängt noch in seiner Schwenkkonsole aus 40-mm-Hohlprofilen mit der gebohrten Stützenplatte und steht auf zwei Kanthölzern auf einer Europalette. Am oberen Konsolarm mit einem zweisträngigen Gehänge gehoben und in 3 m Höhe wieder an einer Hallenstütze montiert, bläst er 3600 m3/h von 15 C auf etwa 36 C erwärmte Luft schräg nach unten in die Halle; die Lamellen stellen die Wurfrichtung ein.",
)

TAG_IDS = ["component", "reclaimed", "used", "hvac", "heating", "ventilation", "unit-heater", "heating-coil", "axial-fan", "louvre", "air-jet", "hydronic", "wall-mounted", "swivel", "industrial-hall", "sheet-steel", "hammer-finish", "copper", "aluminium", "pallet"]
NEW_TAGS = {"unit-heater": T("unit heater", "Lufterhitzer"), "hammer-finish": T("hammer finish", "Hammerschlaglack")}

PROVENANCE = {
    "author": "Semio staffage realistic author of row 74, used and reclaimed completion",
    "method": "handcrafted",
    "created": "2026-12-23",
    "references": [
        {"id": "class-data-note", "citation": "Manufacturer class data of water-fed wall unit heaters of frame size 63 with one 450 mm axial fan (public data sheet families of German and Polish makers of the 1980s to 2000s, quoted as orders of magnitude from memory of the data sheets, not retrieved for this asset): casing 0.60 to 0.65 m square and 0.30 to 0.38 m deep, 20 to 30 kW at 80/60 C water and 15 C intake air with a two-row copper-aluminium coil, 3000 to 4500 m3/h, three-phase external-rotor motor 0.12 to 0.25 kW at 900 to 1350 1/min, connections R 1, 35 to 50 kg without bracket. Every number derived from it is tagged authored-estimate."},
        {"id": "recknagel-2019", "citation": "Recknagel, H., Sprenger, E., Albers, K.-J. (eds.) (2019). Taschenbuch für Heizung + Klimatechnik, 79th ed., ITM InnoTech Medien. Sections on unit heaters (Luftheizgeräte, Wandlufterhitzer): mounting height, throw, outlet temperatures of 30 to 45 C, air-side heat balance."},
        {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification, Part 1: Construction specification for 800 mm x 1200 mm flat wooden pallets (EUR pallet: 1200 x 800 x 144 mm, top deck 3 x 145 + 2 x 100 mm boards of 22 mm, three 145 mm stringer boards, nine blocks 78 mm high, bottom 2 x 100 + 1 x 145 mm boards)."},
        {"id": "en-10219-2", "citation": "EN 10219-2:2019 Cold formed welded steel structural hollow sections, Part 2: Tolerances, dimensions and sectional properties (square 40 x 40 x 3: 3.41 kg/m, A 4.21 cm2, I 9.32 cm4)."},
        {"id": "en-10255", "citation": "EN 10255:2004+A1:2007 Non-alloy steel tubes suitable for welding and threading (medium series R 1: outside diameter 33.7 mm, wall 3.25 mm)."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (softwood 500 kg/m3, 0.13 W/mK, 1600 J/kgK)."},
        {"id": "incropera-2011", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2011). Fundamentals of Heat and Mass Transfer, 7th ed., Wiley. Appendix A (properties of steel, aluminium, copper, polymers) and Table A.11 (emissivities of paints, oxidised metals and lampblack)."},
        {"id": "ashrae-2021", "citation": "ASHRAE Handbook Fundamentals (2021), Chapter 4 Heat Transfer (emissivity and absorptance of painted and weathered metal surfaces) and Chapter 21 (air-side heat balance of heating coils)."},
    ],
    "notes": T(
        "Class data of a frame-size-63 hall unit heater as it comes back from a dismantled workshop: drained, the stubs cut 60 mm beside the casing and capped, the motor cable cut, the yoke unbolted from the column with its four anchor holes empty, the paint soot-stained around the outlet and one louvre loose on its pivot. Nothing is measured. The heat balance is the air side: 1.0 m3/s x 1.2 kg/m3 x 1005 J/kgK x 20.7 K = 25 kW; the nameplate power of the asset is the 0.18 kW of the fan motor, the coil is fed from elsewhere. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        "Klassendaten eines Hallen-Lufterhitzers der Baugröße 63, wie er aus einer rückgebauten Werkstatt zurückkommt: entleert, die Stutzen 60 mm neben dem Gehäuse abgetrennt und verschlossen, das Motorkabel abgeschnitten, die Konsole von der Stütze gelöst mit vier leeren Ankerlöchern, der Lack um den Ausblas verrußt und eine Lamelle lose auf ihrem Zapfen. Nichts ist gemessen. Die Wärmebilanz ist die Luftseite: 1,0 m3/s x 1,2 kg/m3 x 1005 J/kgK x 20,7 K = 25 kW; die Nennleistung des Assets sind die 0,18 kW des Ventilatormotors, das Register wird von außen gespeist. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.",
    ),
}

MATERIALS = [
    {"id": "pallet-softwood", "title": T("Weathered pallet softwood (spruce, pine)", "Verwittertes Palettenholz (Fichte, Kiefer)"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": 520, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 10000000000, "source": "literature", "reference": "en-iso-10456"},
    {"id": "bracket-steel", "title": T("Black painted structural steel with rust at the edges", "Schwarz lackierter Baustahl mit Rost an den Kanten"), "emissivity": 0.9, "solarAbsorptivity": 0.88, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "literature", "reference": "incropera-2011"},
    {"id": "hammer-finish", "title": T("Soot-stained grey hammer-finish paint on sheet steel", "Verrußter grauer Hammerschlaglack auf Stahlblech"), "emissivity": 0.92, "solarAbsorptivity": 0.75, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 180000000, "source": "authored-estimate", "reference": "ashrae-2021"},
    {"id": "aluminium-fins", "title": T("Dusty aluminium fins on copper tubes", "Verstaubte Aluminiumlamellen auf Kupferrohren"), "emissivity": 0.3, "solarAbsorptivity": 0.5, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "source": "authored-estimate", "reference": "incropera-2011"},
    {"id": "louvre-aluminium", "title": T("Dull anodised aluminium louvre profile", "Stumpf eloxiertes Aluminium-Lamellenprofil"), "emissivity": 0.75, "solarAbsorptivity": 0.4, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "source": "literature", "reference": "incropera-2011"},
    {"id": "motor-paint", "title": T("Black painted motor and impeller steel", "Schwarz lackierter Motor- und Laufradstahl"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "source": "literature", "reference": "incropera-2011"},
    {"id": "guard-wire", "title": T("Zinc-plated steel wire, dulled", "Verzinkter Stahldraht, matt geworden"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "source": "literature", "reference": "ashrae-2021"},
    {"id": "steel-pipe", "title": T("Threaded steel tube with flaking primer", "Gewinderohr aus Stahl mit abblätternder Grundierung"), "emissivity": 0.8, "solarAbsorptivity": 0.75, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "source": "literature", "reference": "incropera-2011"},
    {"id": "pe-cap", "title": T("Red polyethylene protective cap and cable sheath", "Rote Polyethylen-Schutzkappe und Kabelmantel"), "emissivity": 0.92, "solarAbsorptivity": 0.6, "densityKgM3": 950, "conductivityWmK": 0.4, "specificHeatJKgK": 1900, "source": "literature", "reference": "incropera-2011"},
    {"id": "plate-aluminium", "title": T("Faded aluminium type plate", "Verblasstes Aluminium-Typenschild"), "emissivity": 0.2, "solarAbsorptivity": 0.4, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "source": "literature", "reference": "incropera-2011"},
    {"id": "soot", "title": T("Soot film on the paint", "Rußfilm auf dem Lack"), "emissivity": 0.96, "solarAbsorptivity": 0.95, "densityKgM3": 1800, "conductivityWmK": 0.1, "specificHeatJKgK": 800, "source": "literature", "reference": "incropera-2011"},
    {"id": "rust", "title": T("Rust film where the black paint has gone", "Rostfilm, wo der schwarze Lack fehlt"), "emissivity": 0.85, "solarAbsorptivity": 0.8, "densityKgM3": 5200, "conductivityWmK": 1, "specificHeatJKgK": 650, "source": "literature", "reference": "incropera-2011"},
]

RIG = {
    "kind": "mechanical",
    "root": "yard",
    "bones": [
        {"id": "yard", "parent": None, "title": T("Yard floor at the pallet (massless reference)", "Lagerboden an der Palette (masseloser Bezug)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        {"id": "pallet", "parent": "yard", "title": T("Euro pallet 1200 x 800 x 144 mm with two battens 80 x 50 mm, stays on the floor", "Europalette 1200 x 800 x 144 mm mit zwei Kanthölzern 80 x 50 mm, bleibt am Boden"), "x": -0.40, "y": 0, "angleDeg": 0, "lengthM": 0.80, "joint": {"type": "fixed"}, "mass": {"kg": 25.6, "comX": 0.40, "comY": 0.08, "distribution": "point", "source": "literature", "reference": "en-13698-1"}},
        {"id": "unit", "parent": "yard", "title": T("Unit heater: casing, coil, fan motor and guard (lifted and hung vertically)", "Lufterhitzer: Gehäuse, Register, Ventilatormotor und Schutzkorb (senkrecht gehoben und aufgehängt)"), "x": -0.037, "y": 0.194, "angleDeg": 0, "lengthM": 0.35, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3.2}, "mass": {"kg": 46, "comX": 0.16, "comY": 0.31, "distribution": "point", "source": "authored-estimate", "reference": "class-data-note"}},
        {"id": "bracket", "parent": "unit", "title": T("Swivel yoke: column plate, upright and two arms of square hollow section 40 x 40 x 3 with the pivot bearings, clamped", "Schwenkkonsole: Stützenplatte, Pfosten und zwei Arme aus Quadratrohr 40 x 40 x 3 mit den Drehlagern, geklemmt"), "x": -0.358, "y": -0.05, "angleDeg": 0, "lengthM": 0.573, "joint": {"type": "fixed"}, "mass": {"kg": 11.9, "comX": 0.121, "comY": 0.36, "distribution": "point", "source": "literature", "reference": "en-10219-2"}, "section": {"areaM2": 0.000421, "secondMomentM4": 0.0000000932, "extremeFibreM": 0.02, "material": "bracket-steel", "title": T("Square hollow section 40 x 40 x 3", "Quadratrohr 40 x 40 x 3")}},
        {"id": "fan", "parent": "unit", "title": T("Axial impeller 450 mm on the rotor of the motor (its 2 kg counted in the unit)", "Axiallaufrad 450 mm auf dem Rotor des Motors (seine 2 kg im Gerät enthalten)"), "x": -0.008, "y": 0.31, "angleDeg": 0, "lengthM": 0.04, "joint": {"type": "revolute", "continuousTwist": True}},
    ]
    + [{"id": f"louvre-{k + 1}", "parent": "unit", "title": T(f"Louvre {k + 1} from below on its pivot pins (counted in the unit)", f"Lamelle {k + 1} von unten auf ihren Zapfen (im Gerät enthalten)"), "x": 0.337, "y": round(0.085 + 0.09 * k, 6), "angleDeg": 0, "lengthM": 0.0425, "joint": {"type": "revolute", "minDeg": -60, "maxDeg": 30}} for k in range(6)],
}

ANCHORS = [
    {"id": "pallet-contact-rear", "bone": "pallet", "x": 0.05, "y": 0, "kind": "contact", "title": T("Rear bottom board of the pallet on the yard floor", "Hinteres Bodenbrett der Palette auf dem Lagerboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.10, "footprintWidthM": 1.2, "frictionCoefficient": 0.5},
    {"id": "pallet-contact-mid", "bone": "pallet", "x": 0.40, "y": 0, "kind": "contact", "title": T("Middle bottom board of the pallet on the yard floor", "Mittleres Bodenbrett der Palette auf dem Lagerboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.145, "footprintWidthM": 1.2, "frictionCoefficient": 0.5},
    {"id": "pallet-contact-front", "bone": "pallet", "x": 0.75, "y": 0, "kind": "contact", "title": T("Front bottom board of the pallet on the yard floor", "Vorderes Bodenbrett der Palette auf dem Lagerboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.10, "footprintWidthM": 1.2, "frictionCoefficient": 0.5},
    {"id": "sling-rear", "bone": "bracket", "x": 0.30, "y": 0.72, "kind": "support", "title": T("Rear leg of the sling around the upper yoke arm", "Hinterer Strang des Gehänges um den oberen Konsolarm"), "support": "pin"},
    {"id": "sling-front", "bone": "bracket", "x": 0.57, "y": 0.72, "kind": "support", "title": T("Front leg of the sling around the upper yoke arm", "Vorderer Strang des Gehänges um den oberen Konsolarm"), "support": "pin"},
    {"id": "column-bolts-top", "bone": "bracket", "x": 0, "y": 0.66, "kind": "support", "title": T("Upper pair of anchor bolts of the column plate", "Oberes Ankerbolzenpaar der Stützenplatte"), "support": "pin"},
    {"id": "column-bolts-bottom", "bone": "bracket", "x": 0, "y": 0.06, "kind": "support", "title": T("Lower pair of anchor bolts of the column plate", "Unteres Ankerbolzenpaar der Stützenplatte"), "support": "pin"},
    {"id": "louvre-outlet", "bone": "unit", "x": 0.38, "y": 0.31, "kind": "emitter", "title": T("Centre of the louvre opening", "Mitte der Lamellenöffnung")},
    {"id": "coil-centre", "bone": "unit", "x": 0.205, "y": 0.31, "kind": "load", "title": T("Centre of the heating coil (water filling, fan thrust)", "Mitte des Heizregisters (Wasserfüllung, Ventilatorschub)")},
]

PALLET_CONTACTS = ["pallet-contact-rear", "pallet-contact-mid", "pallet-contact-front"]
SLINGS = ["sling-rear", "sling-front"]
BOLTS = ["column-bolts-top", "column-bolts-bottom"]
REGION_IDS = ["pallet", "bracket", "casing", "coil", "louvres", "fan", "water-connections"]


def bind(column):
    """🌬️ The region bindings of a pose: everything in the still air of a hall without sun, the pallet on the floor, the column plate on the column when `column`."""
    out = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in REGION_IDS}
    out["pallet"]["contact"] = {"fraction": 0.12, "tempC": 14}
    if column:
        out["bracket"]["contact"] = {"fraction": 0.1, "tempC": 15}
    return out


def state(heating, fan, column):
    """🌡️ The thermal binding of a pose: heating circuit and fan level, the jet following the fan."""
    return {"operating": {"heating-circuit": heating, "fan-speed": fan}, "regions": bind(column), "emitters": {"warm-air-jet": fan}}


def louvres(angle, **other):
    """🪟️ Bone offsets that set all six louvres to `angle`."""
    out = {f"louvre-{k}": {"angleDeg": angle} for k in range(1, 7)}
    out.update(other)
    return out


UP = {"unit": {"dy": 2.856}}
SERVICE_LOADS = [
    {"id": "water-filling", "kind": "equipment", "title": T("Water filling of the coil 3.2 l", "Wasserfüllung des Registers 3,2 l"), "anchor": "coil-centre", "fxN": 0, "fyN": -31, "source": "authored-estimate", "reference": "class-data-note"},
    {"id": "fan-thrust", "kind": "equipment", "title": T("Reaction of the air jet 4 N", "Rückstoß des Luftstrahls 4 N"), "anchor": "coil-centre", "fxN": -4, "fyN": 0, "source": "authored-estimate", "reference": "recknagel-2019"},
]
POSES = [
    {"id": "stored", "title": T("Stored on the pallet", "Auf der Palette gelagert"), "description": T("Drained and capped, the heater stands in its yoke on two battens on a Euro pallet in the dealer's hall; the fifth louvre has lost its friction spring and hangs down.", "Entleert und verschlossen steht der Lufterhitzer in seiner Konsole auf zwei Kanthölzern auf einer Europalette in der Halle des Händlers; die fünfte Lamelle hat ihre Klemmfeder verloren und hängt herab."), "bones": {"louvre-5": {"angleDeg": -38}}, "ground": "authored", "contacts": PALLET_CONTACTS, "thermal": state(0, 0, False), "loads": []},
    {"id": "lifted", "title": T("Lifted at the upper yoke arm", "Am oberen Konsolarm gehoben"), "description": T("A two-leg sling around the upper arm on both sides of the centre of mass carries the 58 kg of heater and yoke 0.50 m above the pallet, which stays on the floor with its battens.", "Ein zweisträngiges Gehänge um den oberen Arm beidseits des Schwerpunkts trägt die 58 kg von Lufterhitzer und Konsole 0,50 m über der Palette, die mit ihren Kanthölzern am Boden bleibt."), "bones": {"unit": {"dy": 0.5}, "louvre-5": {"angleDeg": -38}}, "ground": "authored", "contacts": PALLET_CONTACTS + SLINGS, "thermal": state(0, 0, False), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled 3 m up, heating at 80/60 C", "In 3 m Höhe wieder montiert, Heizbetrieb 80/60 C"), "description": T("The column plate is bolted to a hall column with the lower arm 3.0 m above the floor, flow and return are connected at 80/60 C, the fan runs at full speed and all six louvres, the loose one clamped again, point 20 degrees down: 1.0 m3/s of air leaves about 21 K warmer than it entered.", "Die Stützenplatte ist an einer Hallenstütze verschraubt, der untere Arm 3,0 m über dem Boden, Vor- und Rücklauf sind mit 80/60 C angeschlossen, der Ventilator läuft auf voller Drehzahl, und alle sechs Lamellen, die lose wieder geklemmt, zeigen 20 Grad nach unten: 1,0 m3/s Luft treten etwa 21 K wärmer aus, als sie eintraten."), "bones": louvres(-20, **UP), "ground": "authored", "contacts": BOLTS + PALLET_CONTACTS, "thermal": state(1, 1, True), "loads": SERVICE_LOADS},
    {"id": "reinstalled-off", "title": T("Reinstalled, switched off", "Wieder montiert, abgeschaltet"), "description": T("Outside the heating period the valve is shut and the fan stands still: the heater hangs on the column at room temperature, filled with cold water.", "Außerhalb der Heizzeit ist das Ventil geschlossen und der Ventilator steht: der Lufterhitzer hängt mit Raumtemperatur an der Stütze, mit kaltem Wasser gefüllt."), "bones": louvres(-20, **UP), "ground": "authored", "contacts": BOLTS + PALLET_CONTACTS, "thermal": state(0, 0, True), "loads": SERVICE_LOADS[:1]},
]


def sweep_key(t, angle, turns, ease):
    """🎞️ A key of the louvre clip: all louvres at `angle`, the impeller after `turns` revolutions."""
    return {"t": t, "pose": "reinstalled", "ease": ease, "bones": louvres(angle, fan={"twistDeg": 360 * turns})}


CLIPS = [
    {"id": "lift", "title": T("Lift from the pallet", "Anheben von der Palette"), "description": T("The sling is taken up for two seconds, then the hoist lifts heater and yoke 0.50 m in six seconds; pallet and battens stay on the floor.", "Das Gehänge wird zwei Sekunden lang gestrafft, dann hebt der Kettenzug Lufterhitzer und Konsole in sechs Sekunden um 0,50 m; Palette und Kanthölzer bleiben am Boden."), "durationS": 8, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 8} for a in PALLET_CONTACTS] + [{"anchor": a, "fromS": 2, "toS": 8} for a in SLINGS],
     "phases": [{"id": "sling-up", "fromS": 0, "toS": 2, "title": T("Sling taken up", "Gehänge gestrafft")}, {"id": "hoist", "fromS": 2, "toS": 8, "title": T("Hoist", "Heben")}],
     "events": [{"t": 2, "kind": "contact-on", "title": T("Sling carries the load", "Gehänge trägt die Last")}, {"t": 2, "kind": "motion", "title": T("Heater leaves the battens", "Lufterhitzer verlässt die Kanthölzer")}],
     "tracks": []},
    {"id": "louvre-sweep", "title": T("Setting the louvres while heating", "Lamellen verstellen im Heizbetrieb"), "description": T("A 12 s loop of the reinstalled heater: the impeller turns (slowed to one revolution per second so that it can be read) while the louvres are set from 20 degrees down to 50 degrees down, up to 10 degrees above the horizontal and back.", "Eine Schleife von 12 s des wieder montierten Lufterhitzers: das Laufrad dreht (zum Ablesen auf eine Umdrehung je Sekunde verlangsamt), während die Lamellen von 20 Grad abwärts auf 50 Grad abwärts, bis 10 Grad über die Waagerechte und zurück gestellt werden."), "durationS": 12, "fps": 30, "loop": True, "rootMotion": "none",
     "keys": [sweep_key(0, -20, 0, "smooth"), sweep_key(3, -50, 3, "smooth"), sweep_key(5, -50, 5, "smooth"), sweep_key(9, 10, 9, "smooth"), sweep_key(12, -20, 12, "smooth")],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in BOLTS + PALLET_CONTACTS],
     "phases": [{"id": "down", "fromS": 0, "toS": 5, "title": T("Throw to the floor", "Wurf zum Boden")}, {"id": "up", "fromS": 5, "toS": 9, "title": T("Throw across the hall", "Wurf durch die Halle")}, {"id": "back", "fromS": 9, "toS": 12, "title": T("Back to the set angle", "Zurück zum Einstellwinkel")}],
     "events": [{"t": 3, "kind": "motion", "title": T("Louvres 50 degrees down", "Lamellen 50 Grad abwärts")}, {"t": 9, "kind": "motion", "title": T("Louvres 10 degrees up", "Lamellen 10 Grad aufwärts")}],
     "tracks": []},
]


def region(rid, en, de, kind, model, mat, area, geom, cap, length, src="authored-estimate", refid="class-data-note", **extra):
    """🔥️ A thermal region without layers, under the hall roof (no sky)."""
    d = {"id": rid, "title": T(en, de), "kind": kind, "model": model, "material": mat, "areaM2": area, "characteristicLengthM": length, "geometry": geom, "skyViewFactor": 0, "layers": [], "heatCapacityJM2K": cap, "source": src, "reference": refid}
    d.update(extra)
    return d


ROWS = [{"v": 0.5, "supplyTempC": 60, "returnTempC": 45}, {"v": 1, "supplyTempC": 80, "returnTempC": 60}]
AREAS = {"pallet": 3.4, "bracket": 0.6, "casing": 2.1, "coil": 12.5, "louvres": 0.6, "fan": 0.375, "water-connections": 0.021}
THERMAL = {
    "environment": {"airTempC": 15, "meanRadiantTempC": 14, "skyTempC": 14, "groundTempC": 14, "relativeHumidity": 0.45, "windMS": 0.1, "windDirectionDeg": 180, "solarWM2": 0, "diffuseFraction": 0.3, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "heating-circuit", "title": T("Heating water", "Heizwasser"), "levels": [{"v": 0, "title": T("Valve shut", "Ventil zu")}, {"v": 0.5, "title": T("Flow 60 C, return 45 C", "Vorlauf 60 C, Rücklauf 45 C")}, {"v": 1, "title": T("Flow 80 C, return 60 C", "Vorlauf 80 C, Rücklauf 60 C")}]},
        {"id": "fan-speed", "title": T("Fan speed", "Ventilatordrehzahl"), "levels": [{"v": 0, "title": T("Stopped", "Stillstand")}, {"v": 0.7, "title": T("Low step (star)", "Kleine Stufe (Stern)")}, {"v": 1, "title": T("High step (delta), 3600 m3/h", "Große Stufe (Dreieck), 3600 m3/h")}]},
    ],
    "regions": [
        region("pallet", "Euro pallet and battens", "Europalette und Kanthölzer", "surface", "passive", "pallet-softwood", AREAS["pallet"], "horizontal-plate-up", 18300, 0.8, src="authored-estimate", refid="en-iso-10456"),
        region("bracket", "Swivel yoke with column plate", "Schwenkkonsole mit Stützenplatte", "surface", "passive", "bracket-steel", AREAS["bracket"], "vertical-plate", 10800, 0.72, refid="en-10219-2"),
        region("casing", "Hammer-finish casing with back panel, terminal box and type plate", "Gehäuse mit Hammerschlaglack, Rückwand, Klemmenkasten und Typenschild", "surface", "operating", "hammer-finish", AREAS["casing"], "vertical-plate", 3600, 0.62, operating={"key": "heating-circuit", "heatW": 120}),
        region("coil", "Two-row copper-aluminium heating coil", "Zweireihiges Kupfer-Aluminium-Heizregister", "heater", "hydronic", "aluminium-fins", AREAS["coil"], "vertical-plate", 700, 0.07, areaBasis="exchange", hydronic={"key": "heating-circuit", "rows": ROWS, "flowPosition": 0.5, "filmM2KW": 0.02}, ratedPowerW=0, ratedPowerBasis="passive"),
        region("louvres", "Six adjustable outlet louvres", "Sechs verstellbare Ausblaslamellen", "surface", "passive", "louvre-aluminium", AREAS["louvres"], "horizontal-plate-up", 3600, 0.085),
        region("fan", "Fan motor, impeller and wire guard", "Ventilatormotor, Laufrad und Drahtschutzkorb", "engine", "operating", "motor-paint", AREAS["fan"], "vertical-plate", 9000, 0.45, operating={"key": "fan-speed", "heatW": 50}, ratedPowerW=180, ratedPowerBasis="electrical-input"),
        region("water-connections", "Flow and return stubs with caps", "Vor- und Rücklaufstutzen mit Kappen", "heater", "hydronic", "steel-pipe", AREAS["water-connections"], "cylinder", 11700, 0.034, refid="en-10255", hydronic={"key": "heating-circuit", "rows": ROWS, "flowPosition": 0.5, "filmM2KW": 0.002}),
    ],
    "emitters": [
        {"id": "warm-air-jet", "kind": "fan", "title": T("Warm air thrown down through the louvres", "Durch die Lamellen nach unten geworfene Warmluft"), "anchor": "louvre-outlet", "directionDeg": 340, "diameterM": 0.54, "operatingKey": "fan-speed", "volumeFlowM3S": 1.0, "temperatureRiseK": 20.7, "source": "authored-estimate", "reference": "recknagel-2019"},
    ],
    "assumptions": [
        T("Reference case: a hall in the heating period at 15 C air and 14 C surfaces, no sun, still air; the dealer's hall and the reinstalled place are the same case.", "Referenzfall: eine Halle in der Heizzeit mit 15 C Luft und 14 C Oberflächen, ohne Sonne, ruhende Luft; die Halle des Händlers und der neue Einbauort sind derselbe Fall."),
        T("Stored and lifted, the heater is drained and cold: every surface follows the room. Reinstalled, the coil is a hydronic exchange surface of about 12.5 m2 of fins at 80/60 C, the casing loses about 120 W of its own, and the 25 kW leave with the air: 1.0 m3/s warmed by 20.7 K.", "Gelagert und gehoben ist der Lufterhitzer entleert und kalt: jede Fläche folgt dem Raum. Wieder montiert ist das Register eine wasserführende Austauschfläche von etwa 12,5 m2 Lamellen bei 80/60 C, das Gehäuse gibt selbst etwa 120 W ab, und die 25 kW gehen mit der Luft: 1,0 m3/s um 20,7 K erwärmt."),
        T("Nameplate: 0.18 kW electrical input of the fan motor, of which about 50 W are released at motor and impeller; the coil is fed from the boiler and is passive with 0 W.", "Typenschild: 0,18 kW elektrische Aufnahme des Ventilatormotors, davon werden etwa 50 W an Motor und Laufrad frei; das Register wird vom Kessel gespeist und ist passiv mit 0 W."),
        T("The jet is authored at 20 degrees below the horizontal, the louvre angle of the reinstalled pose; the louvre clip turns the blades, the jet direction of the model stays.", "Der Strahl ist 20 Grad unter der Waagerechten angesetzt, dem Lamellenwinkel der Einbaupose; der Lamellen-Clip dreht die Lamellen, die Strahlrichtung des Modells bleibt."),
        T("Used surfaces: the hammer-finish paint is soot-stained and absorbs 0.75 instead of about 0.55 when new, the zinc of the guard wire has dulled to an emissivity of 0.28, the fins are dusty at 0.3.", "Gebrauchte Flächen: der Hammerschlaglack ist verrußt und absorbiert 0,75 statt etwa 0,55 im Neuzustand, das Zink des Korbdrahts ist matt mit Emissionsgrad 0,28, die Lamellen des Registers sind verstaubt mit 0,3."),
    ],
}

STRUCTURE = {
    "gravityMS2": 9.81,
    "dynamics": "quasi-static",
    "supports": [],
    "assumptions": [
        T("Each pose names its supports: the three bottom boards of the pallet as floor contacts, the two sling legs on the upper yoke arm when lifted, the two bolt pairs of the column plate when reinstalled; the solver treats the asset as one rigid body, so the pallet left on the floor shares the supports of the lifted or reinstalled heater by stiffness, not as a separate body.", "Jede Pose nennt ihre Auflager: die drei Bodenbretter der Palette als Bodenkontakte, die zwei Stränge des Gehänges am oberen Konsolarm beim Heben, die zwei Bolzenpaare der Stützenplatte nach dem Wiedereinbau; der Löser behandelt das Asset als einen starren Körper, die am Boden gebliebene Palette teilt daher die Auflager des gehobenen oder montierten Lufterhitzers nach Steifigkeit, nicht als eigener Körper."),
        T("Masses: Euro pallet 23.6 kg (0.0453 m3 of softwood at 520 kg/m3) and two battens 2.0 kg; heater 46 kg drained (casing and back panel about 12 kg, coil with headers 15 kg, motor, impeller and guard 12 kg, louvres 2 kg, stubs, box and fixings 5 kg); yoke 11.9 kg (plate 720 x 120 x 8 mm 5.4 kg, 1.77 m of hollow section at 3.41 kg/m 6.0 kg, two bearings 0.4 kg). Total 83.5 kg.", "Massen: Europalette 23,6 kg (0,0453 m3 Nadelholz zu 520 kg/m3) und zwei Kanthölzer 2,0 kg; Lufterhitzer 46 kg entleert (Gehäuse und Rückwand etwa 12 kg, Register mit Sammlern 15 kg, Motor, Laufrad und Korb 12 kg, Lamellen 2 kg, Stutzen, Kasten und Kleinteile 5 kg); Konsole 11,9 kg (Platte 720 x 120 x 8 mm 5,4 kg, 1,77 m Hohlprofil zu 3,41 kg/m 6,0 kg, zwei Lager 0,4 kg). Summe 83,5 kg."),
        T("Reinstalled, the heater hangs 0.53 m in front of the column plate: the two arms of hollow section 40 x 40 x 3 (EN 10219-2) carry it as cantilevers, the bolt pairs 0.60 m apart take the moment of about 0.25 kNm as a couple of 0.4 kN; the 3.2 l of water and the 4 N reaction of the jet are service loads at the coil.", "Wieder montiert hängt der Lufterhitzer 0,53 m vor der Stützenplatte: die zwei Arme aus Hohlprofil 40 x 40 x 3 (EN 10219-2) tragen ihn als Kragarme, die Bolzenpaare im Abstand von 0,60 m nehmen das Moment von etwa 0,25 kNm als Kräftepaar von 0,4 kN auf; die 3,2 l Wasser und die 4 N Rückstoß des Strahls sind Betriebslasten am Register."),
    ],
    "clinical": False,
}

VALID = {50: {"minDenominator": 20, "maxDenominator": 75}, 100: {"minDenominator": 75, "maxDenominator": 150}, 200: {"minDenominator": 150, "maxDenominator": 350}, 500: {"minDenominator": 350, "maxDenominator": 1000}}
PENS = {50: {"body": 0.35, "detail": 0.25, "texture": 0.13, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.13, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.18}}
FINS_TITLE = T("Coil fins", "Registerlamellen")
SOOT_TITLE = T("Soot stain", "Rußfahne")
RUST_TITLE = T("Rust at edges and cut ends", "Rost an Kanten und Schnittenden")
HATCHES = {50: [{"id": "fins", "title": FINS_TITLE, "pattern": "lines", "angleDeg": 90, "spacingMm": 0.8, "penMm": 0.1}, {"id": "soot", "title": SOOT_TITLE, "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.5, "penMm": 0.1}, {"id": "rust", "title": RUST_TITLE, "pattern": "dots", "angleDeg": 45, "spacingMm": 0.4, "penMm": 0.1}], 100: [{"id": "fins", "title": FINS_TITLE, "pattern": "lines", "angleDeg": 90, "spacingMm": 0.6, "penMm": 0.1}], 200: [], 500: []}


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝️ The eight decisions of a representation, each a pair (en, de)."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


STYLES_NOTE = ("Realistic only; the five styles are drawn afterwards on this rig.", "Nur realistisch; die fünf Stile werden danach auf diesem Rig gezeichnet.")
OVERLAY_NOTE = ("The warm air jet leaves the louvre opening 20 degrees down; forces act at the sling points, the bolt pairs of the column plate and the coil centre.", "Der Warmluftstrahl verlässt die Lamellenöffnung 20 Grad abwärts; Kräfte greifen an den Anschlagpunkten, den Bolzenpaaren der Stützenplatte und der Registermitte an.")
REP_DECISIONS = {
    50: D(
        ("The true views of the 1:50 model: the pallet board by board with the two battens, the yoke with column plate, upright, both arms and the pivot bearings, the casing between the arms, the louvre tips 30 mm proud of the outlet, the dished guard with the motor at the back, the capped stubs and the terminal box on the right side.", "Die wahren Ansichten des 1:50-Modells: die Palette Brett für Brett mit den zwei Kanthölzern, die Konsole mit Stützenplatte, Pfosten, beiden Armen und den Drehlagern, das Gehäuse zwischen den Armen, die Lamellenspitzen 30 mm vor dem Ausblas, der gewölbte Schutzkorb mit dem Motor hinten, die verschlossenen Stutzen und der Klemmenkasten auf der rechten Seite."),
        ("Side: casing side with type plate, soot stain, terminal box, the cut cable and the two red caps, the six louvre tips with the fifth hanging, guard ring, three hoops, the spokes and the motor, the rust at the free end of the upper arm, at head and foot of the upright and at the lower weld. Front: the casing frame, the coil with its fins behind the six louvres, stubs, caps, box and cable on the right, the arms above and below with their rusty cut ends. Plan: casing top with the soot stain, upper arm with rust at its free end and at the weld, guard, stubs and the pallet boards around.", "Seite: Gehäuseseite mit Typenschild, Rußfahne, Klemmenkasten, dem abgeschnittenen Kabel und den zwei roten Kappen, die sechs Lamellenspitzen mit der hängenden fünften, Korbring, drei Ringe, die Speichen und der Motor, der Rost am freien Ende des oberen Arms, an Kopf und Fuß des Pfostens und an der unteren Schweißnaht. Front: der Gehäuserahmen, das Register mit seinen Lamellen hinter den sechs Ausblaslamellen, Stutzen, Kappen, Kasten und Kabel rechts, die Arme oben und unten mit ihren rostigen Schnittenden. Draufsicht: Gehäusedecke mit der Rußfahne, oberer Arm mit Rost am freien Ende und an der Schweißnaht, Korb, Stutzen und die Palettenbretter ringsum."),
        ("The three block rows and the stringers of the pallet coincide in the side view; coil and louvre roots lie behind the casing side and are drawn under it; the stub lies behind its cap in the side view.", "Die drei Klotzreihen und die Längsbretter der Palette fallen in der Seitenansicht zusammen; Register und Lamellenwurzeln liegen hinter der Gehäuseseite und sind darunter gezeichnet; der Stutzen liegt in der Seitenansicht hinter seiner Kappe."),
        ("Screws, sheet folds, the coil headers inside the casing cheeks, the impeller behind the coil, the anchor holes of the column plate (they face the column), the sling and the strap.", "Schrauben, Blechkanten, die Registersammler in den Gehäusewangen, das Laufrad hinter dem Register, die Ankerlöcher der Stützenplatte (sie liegen zur Stütze), das Gehänge und der Gurt."),
        ("Guard wires 4 mm as 0.13 mm strokes, the cable 10 mm as a 0.2 mm stroke; louvres 8 mm (0.16 mm) and bearings 10 mm stay filled.", "Korbdrähte 4 mm als 0,13-mm-Striche, das Kabel 10 mm als 0,2-mm-Strich; Lamellen 8 mm (0,16 mm) und Lager 10 mm bleiben gefüllt."),
        ("Vertical fin lines on the coil, stipple on the soot stain, fine dots on the rust of the yoke.", "Senkrechte Lamellenlinien auf dem Register, Punktierung auf der Rußfahne, feine Punkte auf dem Rost der Konsole."),
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
    100: D(
        ("Drawn for 1:100: the pallet board by board (every board is 22 mm or more), the yoke with a 15 mm plate and the pivot bosses on the arms, the casing with six louvres of 15 mm, the guard with ring, two hoops and four spokes.", "Für 1:100 gezeichnet: die Palette Brett für Brett (jedes Brett hat 22 mm oder mehr), die Konsole mit 15-mm-Platte und den Lagerbuckeln an den Armen, das Gehäuse mit sechs Lamellen von 15 mm, der Korb mit Ring, zwei Ringen und vier Speichen."),
        ("Side: casing side, terminal box, the two stub ends, louvre tips, guard and motor. Front: frame, finned coil, louvres, stubs and box. Plan: casing, upper arm, guard, stubs.", "Seite: Gehäuseseite, Klemmenkasten, die zwei Stutzenenden, Lamellenspitzen, Korb und Motor. Front: Rahmen, Register mit Lamellen, Ausblaslamellen, Stutzen und Kasten. Draufsicht: Gehäuse, oberer Arm, Korb, Stutzen."),
        ("The caps are one with their stubs; the bearings are bosses of the arms; plate and upright stand as two bars.", "Die Kappen sind eins mit ihren Stutzen; die Lager sind Buckel der Arme; Platte und Pfosten stehen als zwei Stäbe."),
        ("Type plate, soot stain, the rust of the yoke, the cut cable, the third hoop and four of the eight spokes.", "Typenschild, Rußfahne, der Rost der Konsole, das abgeschnittene Kabel, der dritte Ring und vier der acht Speichen."),
        ("Guard wires as 0.1 mm strokes; louvres thickened from 8 to 15 mm (0.15 mm).", "Korbdrähte als 0,1-mm-Striche; Lamellen von 8 auf 15 mm verstärkt (0,15 mm)."),
        ("Vertical fin lines on the coil.", "Senkrechte Lamellenlinien auf dem Register."),
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
    200: D(
        ("Drawn for 1:200: the pallet as a deck on nine blocks with the battens, the yoke as a post with two 50 mm arms, the casing as a hollow frame around the coil block, three typified louvres of 30 mm, the guard as one dished cone, the stubs widened from 42 to 60 mm and the terminal box from 50 to 70 mm deep.", "Für 1:200 gezeichnet: die Palette als Deck auf neun Klötzen mit den Kanthölzern, die Konsole als Pfosten mit zwei 50-mm-Armen, das Gehäuse als hohler Rahmen um den Registerblock, drei typisierte Lamellen von 30 mm, der Korb als ein gewölbter Kegel, die Stutzen von 42 auf 60 mm und der Klemmenkasten von 50 auf 70 mm Tiefe verbreitert."),
        ("Side: casing side, three louvre tips (the upper one hanging), terminal box, two stub ends, guard cone. Front: the frame with the coil behind three louvres, stubs and box. Plan: casing top, upper arm, guard cone, stub and box on the deck.", "Seite: Gehäuseseite, drei Lamellenspitzen (die obere hängend), Klemmenkasten, zwei Stutzenenden, Korbkegel. Front: der Rahmen mit dem Register hinter drei Lamellen, Stutzen und Kasten. Draufsicht: Gehäusedecke, oberer Arm, Korbkegel, Stutzen und Kasten auf dem Deck."),
        ("The bottom boards are taken into the nine blocks; six louvres are typified as three; guard wires and motor are one cone; plate and upright are one post; bearings are part of the arms.", "Die Bodenbretter gehen in den neun Klötzen auf; sechs Lamellen sind zu dreien typisiert; Korbdrähte und Motor sind ein Kegel; Platte und Pfosten sind ein Pfosten; die Lager gehören zu den Armen."),
        ("Impeller, fin hatch, cable, type plate, soot and rust.", "Laufrad, Lamellenschraffur, Kabel, Typenschild, Ruß und Rost."),
        ("Nothing is drawn as a stroke; louvres, stubs and terminal box are filled and outlined with a 0.2 mm pen so that they print up to 1:350.", "Nichts ist als Strich gezeichnet; Lamellen, Stutzen und Klemmenkasten sind gefüllt und mit 0,2-mm-Stift umrandet, damit sie bis 1:350 drucken."),
        ("None at this scale.", "Keine in diesem Maßstab."),
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
    500: D(
        ("Drawn for 1:500 as five clean masses that keep the characteristic outline: pallet slab, casing block down to the pallet, fan drum at the back, and the yoke as a post with two arms widened from 40 to 75 mm (0.15 mm on paper).", "Für 1:500 als fünf klare Massen gezeichnet, die den kennzeichnenden Umriss halten: Palettenplatte, Gehäuseblock bis zur Palette, Ventilatortrommel hinten und die Konsole als Pfosten mit zwei von 40 auf 75 mm verbreiterten Armen (0,15 mm auf dem Papier)."),
        ("Side: slab, block, drum, post and both arms. Front: slab, block, upper arm. Plan: slab, block, drum, post and arm.", "Seite: Platte, Block, Trommel, Pfosten und beide Arme. Front: Platte, Block, oberer Arm. Draufsicht: Platte, Block, Trommel, Pfosten und Arm."),
        ("Casing, coil, louvres, stubs and the two battens are one block; guard, motor and impeller are one drum of 0.40 m; plate and upright are one post.", "Gehäuse, Register, Lamellen, Stutzen und die zwei Kanthölzer sind ein Block; Korb, Motor und Laufrad sind eine Trommel von 0,40 m; Platte und Pfosten sind ein Pfosten."),
        ("Louvres, stubs, terminal box and every trace of use below 75 mm.", "Lamellen, Stutzen, Klemmenkasten und jede Gebrauchsspur unter 75 mm."),
        ("Post and arms are widened to 75 mm and, like the drum, outlined with a 0.2 mm pen so that they print up to 1:1000; nothing is a stroke.", "Pfosten und Arme sind auf 75 mm verbreitert und wie die Trommel mit 0,2-mm-Stift umrandet, damit sie bis 1:1000 drucken; nichts ist ein Strich."),
        ("None at this scale.", "Keine in diesem Maßstab."),
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
}

VOLUME_DECISIONS = {
    50: [
        T("Body: the EUR pallet board by board (three bottom boards, nine blocks as three repeated rows, three stringer boards, five top boards) with two battens 80 x 50 mm; the yoke as a column plate 720 x 120 x 8 mm with its four empty 14 mm anchor holes, an upright and two arms of hollow section 40 x 40 x 3 modelled hollow, and two pivot bearings 60 mm across; the casing as a frame 620 x 620 x 350 mm with 40 mm cheeks, a back panel with the 470 mm fan opening, the coil block 70 mm deep, six louvre blades 85 x 8 x 539 mm each on its own bone.", "Körper: die Europalette Brett für Brett (drei Bodenbretter, neun Klötze als drei wiederholte Reihen, drei Längsbretter, fünf Deckbretter) mit zwei Kanthölzern 80 x 50 mm; die Konsole als Stützenplatte 720 x 120 x 8 mm mit ihren vier leeren 14-mm-Ankerlöchern, Pfosten und zwei Arme aus Hohlprofil 40 x 40 x 3, hohl modelliert, und zwei Drehlager von 60 mm; das Gehäuse als Rahmen 620 x 620 x 350 mm mit 40-mm-Wangen, Rückwand mit der Ventilatoröffnung von 470 mm, der Registerblock 70 mm tief, sechs Lamellen 85 x 8 x 539 mm je auf eigenem Knochen."),
        T("Fan: motor 140 mm, hub and five 4 mm blades pitched at 25 degrees (declared sheets) on the fan bone; the guard as a 10 mm ring, three hoops and eight spokes of 4 mm wire on a cone from 500 mm at the panel to the motor (slender). Traces of use: capped stubs R 1, the terminal box with the cut cable (slender), type plate, two soot films and six rust films on the yoke as texture sheets.", "Ventilator: Motor 140 mm, Nabe und fünf 4-mm-Flügel mit 25 Grad Anstellung (als Blätter erklärt) auf dem Ventilatorknochen; der Korb als 10-mm-Ring, drei Ringe und acht Speichen aus 4-mm-Draht auf einem Kegel von 500 mm an der Rückwand bis zum Motor (schlank). Gebrauchsspuren: verschlossene Stutzen R 1, der Klemmenkasten mit dem abgeschnittenen Kabel (schlank), Typenschild, zwei Rußfilme und sechs Rostfilme an der Konsole als Texturblätter."),
        T("Thermal: every body solid by reference in its region, plus the 8 mm outlet patch of the warm air jet in the louvre opening. Structure: pallet and yoke parts as members, the bearings as joints, the casing frame, back panel, guard ring, spokes and motor as the members of the unit, the hub on its bearing, five mass markers (pallet, unit, and the yoke as post and two arms so that each lies in its part).", "Thermisch: jeder Körper per Verweis in seiner Region, dazu die 8 mm dicke Auslassfläche des Warmluftstrahls in der Lamellenöffnung. Tragwerk: Paletten- und Konsolenteile als Stäbe, die Lager als Gelenke, Gehäuserahmen, Rückwand, Korbring, Speichen und Motor als Stäbe des Geräts, die Nabe auf ihrem Lager, fünf Massenmarken (Palette, Gerät und die Konsole als Pfosten und zwei Arme, damit jede in ihrem Teil liegt)."),
    ],
    100: [
        T("Body for 15 mm: the pallet keeps its boards (all 22 mm or more); the column plate is 15 mm, the upright a solid 33 mm bar, the arms solid with the pivot bearings as 10 mm bosses of their profile; the back panel is 15 mm, the louvres 15 mm thick, the caps one with the stubs, the guard a 15 mm ring with two hoops and four spokes; the blades stay declared sheets of 5 mm.", "Körper für 15 mm: die Palette behält ihre Bretter (alle 22 mm oder mehr); die Stützenplatte ist 15 mm, der Pfosten ein voller 33-mm-Stab, die Arme voll mit den Drehlagern als 10-mm-Buckel ihres Profils; die Rückwand ist 15 mm, die Lamellen 15 mm dick, die Kappen eins mit den Stutzen, der Korb ein 15-mm-Ring mit zwei Ringen und vier Speichen; die Flügel bleiben erklärte Blätter von 5 mm."),
        T("Left out: cable, type plate, soot and rust films and the anchor holes. Thermal by reference with a 15 mm outlet patch; structure with the same members, a 40 mm fan bearing and larger mass markers, without separate pivot joints.", "Weggelassen: Kabel, Typenschild, Ruß- und Rostfilme und die Ankerlöcher. Thermisch per Verweis mit 15 mm dicker Auslassfläche; Tragwerk mit denselben Stäben, einem 40-mm-Ventilatorlager und größeren Massenmarken, ohne eigene Drehgelenke."),
    ],
    200: [
        T("Body for 30 mm: the pallet is a 44 mm deck on nine blocks of 100 mm that take the bottom boards in, the yoke a 48 mm post with two 50 mm arms, the casing a hollow frame with a 30 mm back panel and the coil block inside; the six louvres are typified as three blades of 30 mm on the bones of the first, third and fifth louvre (envelope), the guard with motor is one dished cone (envelope); the stubs are widened to 60 mm and the terminal box to 70 mm depth.", "Körper für 30 mm: die Palette ist ein 44-mm-Deck auf neun Klötzen von 100 mm, die die Bodenbretter aufnehmen, die Konsole ein 48-mm-Pfosten mit zwei 50-mm-Armen, das Gehäuse ein hohler Rahmen mit 30-mm-Rückwand und dem Registerblock darin; die sechs Lamellen sind zu drei Lamellen von 30 mm auf den Knochen der ersten, dritten und fünften Lamelle typisiert (Hüllkörper), der Korb mit Motor ist ein gewölbter Kegel (Hüllkörper); die Stutzen sind auf 60 mm, der Klemmenkasten auf 70 mm Tiefe verbreitert."),
        T("Thermal: every body solid by reference in its region with a 30 mm outlet patch, the coil stays reachable by the air; structure: casing frame, back panel and guard cone as the members of the unit.", "Thermisch: jeder Körper per Verweis in seiner Region mit 30 mm dicker Auslassfläche, das Register bleibt von der Luft erreichbar; Tragwerk: Gehäuserahmen, Rückwand und Korbkegel als Stäbe des Geräts."),
    ],
    500: [
        T("Body for 75 mm, five masses: pallet slab, the casing block taken down to the pallet (it takes the two 50 mm battens in), the fan drum of 0.40 m for guard, motor and impeller, the yoke post widened from 48 to 75 mm and the two arms widened from 40 to 75 mm, the upper one sunk 25 mm into the block so that the height stays 0.864 m. The model is minimal.", "Körper für 75 mm, fünf Massen: Palettenplatte, der bis zur Palette geführte Gehäuseblock (er nimmt die zwei 50-mm-Kanthölzer auf), die Ventilatortrommel von 0,40 m für Korb, Motor und Laufrad, der von 48 auf 75 mm verbreiterte Konsolpfosten und die zwei von 40 auf 75 mm verbreiterten Arme, der obere 25 mm in den Block versenkt, damit die Höhe 0,864 m bleibt. Das Modell ist minimal."),
        T("Thermal: a hollow casing frame with 75 mm walls, the coil, three louvre bars and a stub block of 75 mm so that every region keeps a solid; structure: the casing frame as the member of the unit.", "Thermisch: ein hohler Gehäuserahmen mit 75-mm-Wänden, das Register, drei Lamellenbalken und ein Stutzenblock von 75 mm, damit jede Region einen Körper behält; Tragwerk: der Gehäuserahmen als Stab des Geräts."),
    ],
}
