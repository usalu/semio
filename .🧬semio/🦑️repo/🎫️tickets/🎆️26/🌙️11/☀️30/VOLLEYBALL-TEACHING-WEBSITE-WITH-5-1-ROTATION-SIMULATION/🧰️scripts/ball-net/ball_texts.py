"""📝️ The designed data and bilingual texts of `volleyball` and `beach-volleyball`.

Usage: imported by `ball.py` (`CONFIGS`).
"""
import math

from ball import gore_panels, strip_panels
from common import T

SWIRL = math.radians(35)


def tag(i, en, de):
    return {"id": i, "title": T(en, de)}


def decisions(name_en, name_de, mm, panels_en, panels_de, squash_en, squash_de):
    """🗒️ The eight decisions of one scale."""
    return {
        "silhouette": T(f"{name_en}: a circle of {mm} mm on paper in all three views, drawn from the body itself so that spin and squash read the same in side elevation, front elevation and plan.", f"{name_de}: ein Kreis von {mm} mm auf dem Papier in allen drei Ansichten, aus dem Körper selbst gezeichnet, sodass Drall und Stauchung in Seitenansicht, Vorderansicht und Draufsicht gleich lesbar sind."),
        "retained": T(panels_en, panels_de),
        "merged": T("Cover, carcass and bladder are one outline; the valve is not drawn.", "Hülle, Karkasse und Blase sind ein Umriss; das Ventil wird nicht gezeichnet."),
        "omitted": T("Dimples, print, valve and the 2 mm seams themselves: the seams read as the edge between a light and a dark panel.", "Noppen, Aufdruck, Ventil und die 2-mm-Nähte selbst: die Nähte lesen sich als Kante zwischen hellem und dunklem Feld."),
        "thinElements": T(squash_en, squash_de),
        "hatching": T("No hatch: the two cover colours are two grey tones.", "Keine Schraffur: die zwei Hüllenfarben sind zwei Grautöne."),
        "styles": T("Realistic only; the tones stand for yellow (light) and blue (dark).", "Nur realistisch; die Töne stehen für Gelb (hell) und Blau (dunkel)."),
        "overlays": T("Thermal view: one value per colour region; structural views: weight, contact reaction and the mean contact force at the pole.", "Thermische Ansicht: ein Wert je Farbregion; Tragwerksansichten: Gewicht, Auflagerkraft und mittlere Kontaktkraft am Pol."),
    }


def volume_decisions(body_en, body_de):
    return [
        T(body_en, body_de),
        T("Thermal: each panel has a thin cover shell of its own, bound to the region of its colour, so only the outer surface of the sphere exchanges heat (the faces between panels inside the ball belong to no region). Structure: the rigid panels are the member of the spin bone, a small marker at the centre is the 0.27 kg mass.", "Thermisch: jedes Feld hat eine eigene dünne Hüllenschale, gebunden an die Region seiner Farbe, sodass nur die Außenfläche der Kugel Wärme tauscht (die Flächen zwischen den Feldern im Ballinneren gehören zu keiner Region). Tragwerk: die starren Felder sind das Glied des Drallknochens, eine kleine Marke in der Mitte ist die Masse von 0,27 kg."),
    ]


INDOOR_RULES = "fivb-volleyball-rules-2025"
BEACH_RULES = "fivb-beach-volleyball-rules-2025"

REFERENCES_COMMON = [
    {"id": "asai-2010", "citation": "Asai T., Ito S., Seo K., Hitotsubashi A. (2010) Fundamental aerodynamics of a new volleyball. Sports Technology 3(4), 235-239 (drag crisis and unsteady lateral forces of non-spinning volleyballs with dimpled and honeycomb panels)."},
    {"id": "kao-1994", "citation": "Kao S. S., Sellens R. W., Stevenson J. M. (1994) A mathematical model for the trajectory of a spiked volleyball and its coaching application. Journal of Applied Biomechanics 10(2), 95-109 (spike speeds and topspin rates)."},
    {"id": "incropera-2018", "citation": "Bergman T. L., Lavine A. S., Incropera F. P., DeWitt D. P. (2018) Fundamentals of Heat and Mass Transfer, 8th edition, Wiley (emissivities, polymer and elastomer properties, sphere correlations)."},
]

INDOOR = {
    "id": "volleyball",
    "radius": 0.105,
    "massKg": 0.27,
    "toneYellow": 0.88,
    "toneBlue": 0.42,
    "layout": lambda r, scale: {50: lambda: gore_panels(r, 0.03, 4, 16, 6, SWIRL), 100: lambda: gore_panels(r, 0.03, 2, 12, 4, SWIRL), 200: lambda: gore_panels(r, 0, 0, 10, 3, SWIRL), 0: lambda: gore_panels(r, 0, 0, 24, 8, SWIRL)}[scale](),
    "shell": lambda r, scale, thick: {50: lambda: gore_panels(r, 0, 0, 16, 6, SWIRL, thick), 100: lambda: gore_panels(r, 0, 0, 12, 4, SWIRL, thick), 200: lambda: gore_panels(r, 0, 0, 10, 3, SWIRL, thick)}[scale](),
    "title": T("Volleyball", "Volleyball"),
    "summary": T(
        "An indoor volleyball of the FIVB match type: 66 cm circumference (210 mm), 270 g, eight dimpled micro-fibre panels in yellow and blue that swirl from pole to pole, glued over a butyl bladder at about 0.3 bar. It rests on the hall floor, hangs in flight, spins about a lateral axis for topspin, floats without spin and flattens by up to 30 mm at its contact pole on a hand or on the floor.",
        "Ein Hallenvolleyball des FIVB-Spieltyps: 66 cm Umfang (210 mm), 270 g, acht genoppte Mikrofaserfelder in Gelb und Blau, die von Pol zu Pol wirbeln, über einer Butylblase mit etwa 0,3 bar verklebt. Er liegt auf dem Hallenboden, schwebt im Flug, dreht sich für Topspin um eine seitliche Achse, flattert ohne Drall und plattet an seinem Kontaktpol auf einer Hand oder dem Boden um bis zu 30 mm ab.",
    ),
    "distinction": T(
        "The indoor match ball as an object of its own: 210 mm, 270 g, eight two-tone swirl panels, a spin bone for topspin and float, a contact pole that flattens on hand and floor, and the 1 m drop test with its 63 cm rebound.",
        "Der Hallenspielball als eigenes Objekt: 210 mm, 270 g, acht zweifarbige Wirbelfelder, ein Drallknochen für Topspin und Flattern, ein Kontaktpol, der an Hand und Boden abplattet, und die Fallprüfung aus 1 m mit 63 cm Rücksprung.",
    ),
    "tags": [tag("sport", "sport", "Sport"), tag("volleyball", "volleyball", "Volleyball"), tag("ball", "ball", "Ball"), tag("ball-sport", "ball sport", "Ballsport"), tag("indoor", "indoor", "Innenraum"), tag("sports-hall", "sports hall", "Sporthalle")],
    "references": [
        {"id": INDOOR_RULES, "citation": "FIVB Official Volleyball Rules 2025-2028, Rule 3 Balls: spherical, flexible leather or synthetic leather case with a rubber bladder inside; circumference 65-67 cm, weight 260-280 g, inside pressure 0.30-0.325 kg/cm2 (294.3-318.82 mbar).", "url": "https://www.fivb.com/volleyball/the-game/official-volleyball-rules/"},
        {"id": "fivb-homologation-balls", "citation": "FIVB Sports Material Homologation Procedures, volleyballs: laboratory tests of circumference, weight, sphericity, pressure loss and rebound height from a 1 m drop."},
        {"id": "match-ball-catalogue-typical", "citation": "Catalogue data of FIVB-approved indoor match balls with eight swirl panels of dimpled micro-fibre composite in yellow and blue (no brand reproduced)."},
    ]
    + REFERENCES_COMMON,
    "notes": T(
        "Radius 0.105 m (circumference 0.660 m), mass 0.270 kg. The eight panels are typified as eight gores that twist 35 degrees each way between the two poles; the real ball has two interlocking groups of four swirl panels. Cover 1.3 mm and bladder 0.7 mm give 1.87 kg/m2 over 0.1385 m2 (0.26 kg) plus about 8 g of air. Rebound 0.63 m from a 1 m drop (coefficient of restitution 0.79), spike 27 m/s with 10 ms of hand contact, topspin 5 revolutions per second. Contact times, squash depths and forces are authored estimates; nothing is measured.",
        "Radius 0,105 m (Umfang 0,660 m), Masse 0,270 kg. Die acht Felder sind als acht Bahnen typisiert, die sich zwischen den beiden Polen um je 35 Grad verdrehen; der reale Ball hat zwei ineinandergreifende Gruppen von vier Wirbelfeldern. Hülle 1,3 mm und Blase 0,7 mm ergeben 1,87 kg/m2 auf 0,1385 m2 (0,26 kg) plus etwa 8 g Luft. Rücksprung 0,63 m aus 1 m Fallhöhe (Stoßzahl 0,79), Schmetterschlag 27 m/s bei 10 ms Handkontakt, Topspin 5 Umdrehungen je Sekunde. Kontaktzeiten, Stauchtiefen und Kräfte sind Schätzwerte; nichts ist gemessen.",
    ),
    "materials": [
        {"id": "cover-yellow", "title": T("Dimpled micro-fibre composite cover, yellow", "Genoppte Mikrofaser-Verbundhülle, gelb"), "emissivity": 0.92, "solarAbsorptivity": 0.4, "densityKgM3": 900, "conductivityWmK": 0.2, "specificHeatJKgK": 1400, "source": "authored-estimate", "reference": "incropera-2018"},
        {"id": "cover-blue", "title": T("Dimpled micro-fibre composite cover, blue", "Genoppte Mikrofaser-Verbundhülle, blau"), "emissivity": 0.92, "solarAbsorptivity": 0.78, "densityKgM3": 900, "conductivityWmK": 0.2, "specificHeatJKgK": 1400, "source": "authored-estimate", "reference": "incropera-2018"},
        {"id": "bladder-butyl", "title": T("Butyl rubber bladder", "Butylkautschukblase"), "emissivity": 0.9, "densityKgM3": 1000, "conductivityWmK": 0.09, "specificHeatJKgK": 1950, "source": "literature", "reference": "incropera-2018"},
    ],
    "environment": {"airTempC": 22, "meanRadiantTempC": 22, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "referenceEnvironment": "office-neutral",
    "sunlit": 0,
    "skyView": 0.5,
    "groundTempC": 22,
    "restContact": 0.01,
    "bounceContact": 0.05,
    "footprintM": 0.03,
    "friction": 0.5,
    "flightHeightM": 2.6,
    "hitHeightM": 3.0,
    "hitSpeedMS": 27,
    "hitContactS": 0.01,
    "hitPoleDeg": 20,
    "hitPressM": 0.024,
    "hitSpinRevS": 5,
    "hitReference": "kao-1994",
    "rulesReference": INDOOR_RULES,
    "spinTurnS": 0.2,
    "reboundM": 0.63,
    "bounceContactS": 0.012,
    "bouncePressM": 0.012,
    "extraClips": lambda fly: [],
    "text": {
        "restingTitle": T("Resting on the hall floor", "Auf dem Hallenboden liegend"),
        "resting": T("The ball lies still on the sprung hall floor, its contact pole down.", "Der Ball liegt ruhig auf dem Schwingboden, sein Kontaktpol unten."),
        "flight": T("The ball hangs 2.7 m above the floor, above the top of the men's net (2.43 m), with no contact.", "Der Ball schwebt 2,7 m über dem Boden, über der Oberkante des Männernetzes (2,43 m), ohne Kontakt."),
        "hit": T("At 3.1 m the attacker's hand meets the ball from behind and above: the contact pole is turned 20 degrees above the horizontal towards the hand and pressed 24 mm flat, the mean force of 729 N accelerates the 270 g to 27 m/s within 10 ms.", "In 3,1 m Höhe trifft die Hand der Angreiferin den Ball von hinten oben: der Kontaktpol ist 20 Grad über die Waagerechte zur Hand gedreht und 24 mm flach gedrückt, die mittlere Kraft von 729 N beschleunigt die 270 g in 10 ms auf 27 m/s."),
        "hitLoad": T("Mean hand force of a spike (0.27 kg to 27 m/s in 10 ms)", "Mittlere Handkraft eines Schmetterschlags (0,27 kg auf 27 m/s in 10 ms)"),
        "bounceTitle": T("Flattened on the floor", "Auf dem Boden abgeplattet"),
        "bounce": T("The lowest instant of a bounce from 1 m: the contact pole is flattened by 12 mm on the floor, the ball centre is 12 mm lower.", "Der tiefste Augenblick eines Aufpralls aus 1 m: der Kontaktpol ist auf dem Boden um 12 mm abgeplattet, die Ballmitte liegt 12 mm tiefer."),
        "bounceLoad": T("Mean deceleration force of the 1 m drop (4.43 m/s in, 3.52 m/s out, 12 ms) plus the weight", "Mittlere Verzögerungskraft des Falls aus 1 m (4,43 m/s hinein, 3,52 m/s hinaus, 12 ms) plus Gewicht"),
        "bounceClipTitle": T("Drop test bounce", "Fallprüfung mit Rücksprung"),
        "bounceClip": T("The homologation drop: released with its lowest point 1 m above the floor the ball lands after 0.45 s, flattens for 12 ms, rebounds to 0.63 m and a second time to 0.40 m.", "Der Homologationsfall: mit dem tiefsten Punkt 1 m über dem Boden losgelassen landet der Ball nach 0,45 s, plattet 12 ms lang ab, springt auf 0,63 m und ein zweites Mal auf 0,40 m zurück."),
        "topspin": T("One revolution of topspin in 0.2 s (5 revolutions per second, a jump serve): the top of the ball moves ahead, the swirl panels and the contact pole tumble about the lateral axis. Loop it for any length of flight.", "Eine Topspin-Umdrehung in 0,2 s (5 Umdrehungen je Sekunde, ein Sprungaufschlag): die Balloberseite läuft nach vorn, Wirbelfelder und Kontaktpol taumeln um die seitliche Achse. Für beliebige Flugdauer in Schleife."),
        "float": T("A float serve: almost no spin (a few degrees), so the wake flips from side to side and the ball darts some centimetres left, right, up and down.", "Ein Flatteraufschlag: fast kein Drall (wenige Grad), daher kippt der Nachlauf von Seite zu Seite und der Ball weicht einige Zentimeter nach links, rechts, oben und unten aus."),
        "squash": T("40 ms around a spike at 500 frames per second: the ball hangs, the hand presses the contact pole 24 mm flat within 5 ms, the ball springs back round and leaves at 27 m/s, 20 degrees downwards, with beginning topspin.", "40 ms um einen Schmetterschlag bei 500 Bildern je Sekunde: der Ball schwebt, die Hand drückt den Kontaktpol in 5 ms um 24 mm flach, der Ball federt rund zurück und verlässt die Hand mit 27 m/s, 20 Grad abwärts, mit beginnendem Topspin."),
        "coverLayer": T("Micro-fibre composite cover 1.3 mm on the 0.7 mm butyl bladder", "Mikrofaser-Verbundhülle 1,3 mm auf der 0,7-mm-Butylblase"),
        "region": {"yellow": T("Yellow panels", "Gelbe Felder"), "blue": T("Blue panels", "Blaue Felder")},
        "floorBone": T("Hall floor under the ball", "Hallenboden unter dem Ball"),
        "contactAnchor": T("Contact pole resting on the floor", "Kontaktpol auf dem Boden"),
    },
    "decisions": {
        50: decisions("Indoor volleyball", "Hallenvolleyball", "4.2", "All eight swirl panels, four light (yellow) and four dark (blue), each drawn in its true position at every pose, so a turning ball shows its panels turning.", "Alle acht Wirbelfelder, vier helle (gelb) und vier dunkle (blau), jedes in jeder Pose in seiner wahren Lage gezeichnet, sodass ein drehender Ball seine Felder drehen zeigt.", "The contact cap flattens in four slices of 7.5 mm (0.15 mm on paper each); nothing thinner is drawn.", "Die Kontaktkappe plattet in vier Scheiben von 7,5 mm ab (je 0,15 mm auf dem Papier); Dünneres wird nicht gezeichnet."),
        100: decisions("Indoor volleyball", "Hallenvolleyball", "2.1", "All eight swirl panels in two tones.", "Alle acht Wirbelfelder in zwei Tönen.", "The contact cap flattens in two slices of 15 mm (0.15 mm on paper each).", "Die Kontaktkappe plattet in zwei Scheiben von 15 mm ab (je 0,15 mm auf dem Papier)."),
        200: decisions("Indoor volleyball", "Hallenvolleyball", "1.05", "The round outline in one mean tone; the panels are 0.4 mm wide at most and are not drawn.", "Der runde Umriss in einem mittleren Ton; die Felder sind höchstens 0,4 mm breit und werden nicht gezeichnet.", "The 30 mm squash is 0.15 mm on paper and is not drawn.", "Die Stauchung von 30 mm ist 0,15 mm auf dem Papier und wird nicht gezeichnet."),
        500: decisions("Indoor volleyball", "Hallenvolleyball", "0.42", "A filled dot of 0.42 mm in one mean tone.", "Ein gefüllter Punkt von 0,42 mm in einem mittleren Ton.", "Nothing below the whole ball can be printed.", "Nichts unterhalb des ganzen Balls ist druckbar."),
    },
    "volumeDecisions": {
        50: volume_decisions("Body, authored for 7.5 mm: eight swirl panels as closed solids from the centre to the cover, cut flat 30 mm above the contact pole, and four cap slices of 7.5 mm per panel that follow the press bone with weights 1, 0.75, 0.5 and 0.25, so the cap is a true flat at full press.", "Körper, für 7,5 mm gebaut: acht Wirbelfelder als geschlossene Körper von der Mitte bis zur Hülle, 30 mm über dem Kontaktpol eben abgeschnitten, und je Feld vier Kappenscheiben von 7,5 mm, die dem Druckknochen mit den Gewichten 1, 0,75, 0,5 und 0,25 folgen, sodass die Kappe bei vollem Druck eine echte Ebene ist."),
        100: volume_decisions("Body, authored for 15 mm: the eight swirl panels with coarser facets and two cap slices of 15 mm per panel (weights 1 and 0.5).", "Körper, für 15 mm gebaut: die acht Wirbelfelder mit gröberen Facetten und je Feld zwei Kappenscheiben von 15 mm (Gewichte 1 und 0,5)."),
        200: volume_decisions("Body, authored for 30 mm: the eight swirl panels as rigid solids; the contact cap is merged into them and does not flatten.", "Körper, für 30 mm gebaut: die acht Wirbelfelder als starre Körper; die Kontaktkappe ist mit ihnen verschmolzen und plattet nicht ab."),
        500: volume_decisions("Body, authored for 75 mm: two half balls, one per colour, of the same surface as the four panels they stand for.", "Körper, für 75 mm gebaut: zwei Halbkugeln, eine je Farbe, mit derselben Oberfläche wie die vier Felder, für die sie stehen."),
    },
    "thermalAssumptions": [
        T("Two passive surface regions, the yellow and the blue panels, each half of the 0.1385 m2 sphere; the ball draws no power (0 W) and has no emitters.", "Zwei passive Oberflächenregionen, die gelben und die blauen Felder, je die Hälfte der Kugel von 0,1385 m2; der Ball nimmt keine Leistung auf (0 W) und hat keine Emitter."),
        T("Reference case is a sports hall at 22 degrees without sun: both colours sit at air temperature. In the sun the blue panels (absorptivity 0.78) run warmer than the yellow ones (0.40); the thin cover and bladder (3 kJ/m2K) follow within a minute, the enclosed air (about 5 l) is not modelled as a layer.", "Bezugsfall ist eine Sporthalle bei 22 Grad ohne Sonne: beide Farben liegen auf Lufttemperatur. In der Sonne werden die blauen Felder (Absorptionsgrad 0,78) wärmer als die gelben (0,40); die dünne Hülle und Blase (3 kJ/m2K) folgen innerhalb einer Minute, die eingeschlossene Luft (etwa 5 l) ist nicht als Schicht modelliert."),
    ],
    "structureAssumptions": [
        T("The ball is a point mass of 0.270 kg at its centre. Resting, the floor carries its weight of 2.65 N at the contact pole. In flight there is no support: the poses in the air are ballistic.", "Der Ball ist eine Punktmasse von 0,270 kg in seiner Mitte. In Ruhe trägt der Boden sein Gewicht von 2,65 N am Kontaktpol. Im Flug gibt es kein Auflager: die Posen in der Luft sind ballistisch."),
        T("Contact forces are mean values of the momentum change over the contact time (spike: 0.27 kg x 27 m/s / 10 ms = 729 N; drop from 1 m: 0.27 kg x 7.95 m/s / 12 ms + weight = 181 N); the clips scale them with a half-sine whose peak is 1.571 times the mean. The squash is the geometric flattening of the contact cap, not a solved shell deformation.", "Kontaktkräfte sind Mittelwerte der Impulsänderung über die Kontaktzeit (Schmetterschlag: 0,27 kg x 27 m/s / 10 ms = 729 N; Fall aus 1 m: 0,27 kg x 7,95 m/s / 12 ms + Gewicht = 181 N); die Clips skalieren sie mit einer Sinushalbwelle, deren Spitze das 1,571-fache des Mittelwerts ist. Die Stauchung ist die geometrische Abplattung der Kontaktkappe, keine berechnete Schalenverformung."),
    ],
}


def wind_drift(fly):
    """🌬️ The extra clip of the beach ball."""
    keys = [(0.0, 0.0, 0.0, 0.0, 0.0), (0.5, 0.05, 0.06, 0.02, 8.0), (1.0, 0.09, 0.02, -0.02, 14.0), (1.5, 0.04, -0.05, 0.01, 6.0)]
    return [
        {
            "id": "wind-drift",
            "title": T("Wobble and drift in the wind", "Taumeln und Abdrift im Wind"),
            "description": T("A high ball in a sea breeze of 5 m/s from the side: gusts push the light, soft ball several centimetres off its line, it wobbles and turns slowly. One 2 s loop of the deviation from the still-air path.", "Ein hoher Ball in einer seitlichen Seebrise von 5 m/s: Böen drücken den leichten, weichen Ball mehrere Zentimeter von seiner Linie, er taumelt und dreht sich langsam. Eine 2-s-Schleife der Abweichung von der Bahn in ruhender Luft."),
            "durationS": 2,
            "fps": 30,
            "loop": True,
            "rootMotion": "none",
            "keys": [{"t": t, "pose": "in-flight", "ease": "smooth", "bones": {"travel": {"dx": dx}, "lift": {"dy": round(fly + dy, 4)}, "side": {"dx": dz}, "spin": {"twistDeg": twist}}} for t, dx, dz, dy, twist in keys],
            "contacts": [],
            "phases": [{"id": "gusts", "fromS": 0, "toS": 2, "title": T("Gusts", "Böen"), "ballistic": True}],
            "events": [{"t": 0.5, "kind": "motion", "title": T("Gust pushes the ball to the left", "Bö drückt den Ball nach links")}, {"t": 1.5, "kind": "motion", "title": T("Lull, the ball swings back", "Flaute, der Ball schwingt zurück")}],
            "tracks": [],
        }
    ]


BEACH = dict(INDOOR)
BEACH.update(
    {
        "id": "beach-volleyball",
        "radius": 0.1066,
        "toneYellow": 0.9,
        "toneBlue": 0.4,
        "layout": lambda r, scale: {50: lambda: strip_panels(r, 0.03, 4, 4, 14), 100: lambda: strip_panels(r, 0.03, 2, 3, 10), 200: lambda: strip_panels(r, 0, 0, 2, 8), 0: lambda: strip_panels(r, 0, 0, 6, 20)}[scale](),
        "shell": lambda r, scale, thick: {50: lambda: strip_panels(r, 0, 0, 4, 14, thick), 100: lambda: strip_panels(r, 0, 0, 3, 10, thick), 200: lambda: strip_panels(r, 0, 0, 2, 8, thick)}[scale](),
        "title": T("Beach Volleyball", "Beachvolleyball"),
        "summary": T(
            "A beach volleyball of the FIVB type: 67 cm circumference (213 mm), 270 g, eighteen hand-stitched panels of water-resistant synthetic leather in yellow and blue, six groups of three strips, at only about 0.2 bar and therefore softer than the indoor ball. It rests on hot sand, hangs in flight, spins, floats, drifts in the wind and flattens by up to 30 mm at its contact pole.",
            "Ein Beachvolleyball des FIVB-Typs: 67 cm Umfang (213 mm), 270 g, achtzehn handgenähte Felder aus wasserabweisendem Kunstleder in Gelb und Blau, sechs Gruppen von drei Streifen, mit nur etwa 0,2 bar und daher weicher als der Hallenball. Er liegt auf heißem Sand, schwebt im Flug, dreht sich, flattert, treibt im Wind ab und plattet an seinem Kontaktpol um bis zu 30 mm ab.",
        ),
        "distinction": T(
            "The beach ball beside the indoor ball: 213 mm, 270 g, eighteen stitched strips in six groups, lower pressure and deeper squash, a dead landing on sand (12 cm rebound) and a wind-drift loop.",
            "Der Beachball neben dem Hallenball: 213 mm, 270 g, achtzehn genähte Streifen in sechs Gruppen, geringerer Druck und tiefere Stauchung, ein totes Aufsetzen im Sand (12 cm Rücksprung) und eine Schleife für die Windabdrift.",
        ),
        "tags": [tag("sport", "sport", "Sport"), tag("beach-volleyball", "beach volleyball", "Beachvolleyball"), tag("ball", "ball", "Ball"), tag("ball-sport", "ball sport", "Ballsport"), tag("beach", "beach", "Strand"), tag("outdoor", "outdoor", "Außenbereich")],
        "references": [
            {"id": BEACH_RULES, "citation": "FIVB Official Beach Volleyball Rules 2025-2028, Rule 3 Balls: spherical, flexible material (leather, synthetic leather or similar) that does not absorb humidity, with a rubber bladder; circumference 66-68 cm, weight 260-280 g, inside pressure 0.175-0.225 kg/cm2 (171-221 mbar).", "url": "https://www.fivb.com/beach-volleyball/the-game/official-beach-volleyball-rules/"},
            {"id": "match-ball-catalogue-typical", "citation": "Catalogue data of FIVB-approved beach volleyballs with stitched synthetic leather panels in yellow and blue (no brand reproduced)."},
        ]
        + REFERENCES_COMMON,
        "notes": T(
            "Radius 0.1066 m (circumference 0.670 m), mass 0.270 kg. Eighteen panels in the classic layout: six cube faces of three parallel strips of 30 degrees each, the strips of neighbouring faces at right angles; the middle strips are blue, the outer ones yellow. Rebound on dry loose sand 0.12 m from a 1 m drop and 30 ms of contact, spike 22 m/s with 12 ms of hand contact and a 30 mm squash, topspin 4 revolutions per second, sea breeze 5 m/s: authored estimates; nothing is measured.",
            "Radius 0,1066 m (Umfang 0,670 m), Masse 0,270 kg. Achtzehn Felder in der klassischen Anordnung: sechs Würfelflächen aus drei parallelen Streifen von je 30 Grad, die Streifen benachbarter Flächen rechtwinklig zueinander; die mittleren Streifen sind blau, die äußeren gelb. Rücksprung auf trockenem, losem Sand 0,12 m aus 1 m Fallhöhe bei 30 ms Kontakt, Schmetterschlag 22 m/s bei 12 ms Handkontakt und 30 mm Stauchung, Topspin 4 Umdrehungen je Sekunde, Seebrise 5 m/s: Schätzwerte; nichts ist gemessen.",
        ),
        "materials": [
            {"id": "cover-yellow", "title": T("Stitched synthetic leather cover, yellow", "Genähte Kunstlederhülle, gelb"), "emissivity": 0.92, "solarAbsorptivity": 0.4, "densityKgM3": 900, "conductivityWmK": 0.2, "specificHeatJKgK": 1400, "source": "authored-estimate", "reference": "incropera-2018"},
            {"id": "cover-blue", "title": T("Stitched synthetic leather cover, blue", "Genähte Kunstlederhülle, blau"), "emissivity": 0.92, "solarAbsorptivity": 0.78, "densityKgM3": 900, "conductivityWmK": 0.2, "specificHeatJKgK": 1400, "source": "authored-estimate", "reference": "incropera-2018"},
            {"id": "bladder-butyl", "title": T("Butyl rubber bladder", "Butylkautschukblase"), "emissivity": 0.9, "densityKgM3": 1000, "conductivityWmK": 0.09, "specificHeatJKgK": 1950, "source": "literature", "reference": "incropera-2018"},
        ],
        "environment": {"airTempC": 32, "meanRadiantTempC": 36, "skyTempC": 21, "groundTempC": 50, "relativeHumidity": 0.4, "windMS": 1.5, "windDirectionDeg": 0, "solarWM2": 850, "diffuseFraction": 0.12, "pressurePa": 101325},
        "referenceEnvironment": "summer-hot-sun",
        "sunlit": 0.5,
        "skyView": 0.6,
        "groundTempC": 50,
        "restContact": 0.04,
        "bounceContact": 0.1,
        "footprintM": 0.06,
        "friction": 0.6,
        "hitHeightM": 2.9,
        "hitSpeedMS": 22,
        "hitContactS": 0.012,
        "hitPressM": 0.03,
        "hitSpinRevS": 4,
        "rulesReference": BEACH_RULES,
        "spinTurnS": 0.25,
        "reboundM": 0.12,
        "bounceContactS": 0.03,
        "bouncePressM": 0.008,
        "extraClips": wind_drift,
    }
)
BEACH["text"] = dict(
    INDOOR["text"],
    restingTitle=T("Resting on the sand", "Im Sand liegend"),
    resting=T("The ball lies in a shallow dent of the hot sand, its contact pole down.", "Der Ball liegt in einer flachen Mulde des heißen Sandes, sein Kontaktpol unten."),
    flight=T("The ball hangs 2.7 m above the sand, above the top of the men's net (2.43 m), with no contact.", "Der Ball schwebt 2,7 m über dem Sand, über der Oberkante des Männernetzes (2,43 m), ohne Kontakt."),
    hit=T("At 3.0 m the attacker's hand meets the soft ball from behind and above: the contact pole is turned 20 degrees above the horizontal towards the hand and pressed 30 mm flat, the mean force of 495 N accelerates the 270 g to 22 m/s within 12 ms.", "In 3,0 m Höhe trifft die Hand des Angreifers den weichen Ball von hinten oben: der Kontaktpol ist 20 Grad über die Waagerechte zur Hand gedreht und 30 mm flach gedrückt, die mittlere Kraft von 495 N beschleunigt die 270 g in 12 ms auf 22 m/s."),
    hitLoad=T("Mean hand force of a spike (0.27 kg to 22 m/s in 12 ms)", "Mittlere Handkraft eines Schmetterschlags (0,27 kg auf 22 m/s in 12 ms)"),
    bounceTitle=T("Landing in the sand", "Aufsetzen im Sand"),
    bounce=T("The lowest instant of a landing from 1 m: the sand gives way, the contact pole is flattened by 8 mm.", "Der tiefste Augenblick eines Aufsetzens aus 1 m: der Sand gibt nach, der Kontaktpol ist um 8 mm abgeplattet."),
    bounceLoad=T("Mean deceleration force of the 1 m drop onto sand (4.43 m/s in, 1.53 m/s out, 30 ms) plus the weight", "Mittlere Verzögerungskraft des Falls aus 1 m in den Sand (4,43 m/s hinein, 1,53 m/s hinaus, 30 ms) plus Gewicht"),
    bounceClipTitle=T("Dead bounce on sand", "Toter Aufsprung im Sand"),
    bounceClip=T("Released with its lowest point 1 m above the sand the ball lands after 0.45 s, digs in for 30 ms and comes back only 0.12 m, then hardly at all: on sand a ball that lands is dead.", "Mit dem tiefsten Punkt 1 m über dem Sand losgelassen landet der Ball nach 0,45 s, gräbt sich 30 ms lang ein und kommt nur 0,12 m zurück, danach kaum noch: im Sand ist ein gelandeter Ball tot."),
    topspin=T("One revolution of topspin in 0.25 s (4 revolutions per second): the top of the ball moves ahead, the stitched strips tumble about the lateral axis. Loop it for any length of flight.", "Eine Topspin-Umdrehung in 0,25 s (4 Umdrehungen je Sekunde): die Balloberseite läuft nach vorn, die genähten Streifen taumeln um die seitliche Achse. Für beliebige Flugdauer in Schleife."),
    squash=T("40 ms around a spike at 500 frames per second: the ball hangs, the hand presses the contact pole 30 mm flat within 6 ms, the soft ball springs back round and leaves at 22 m/s, 20 degrees downwards, with beginning topspin.", "40 ms um einen Schmetterschlag bei 500 Bildern je Sekunde: der Ball schwebt, die Hand drückt den Kontaktpol in 6 ms um 30 mm flach, der weiche Ball federt rund zurück und verlässt die Hand mit 22 m/s, 20 Grad abwärts, mit beginnendem Topspin."),
    coverLayer=T("Synthetic leather cover 1.3 mm on the 0.7 mm butyl bladder", "Kunstlederhülle 1,3 mm auf der 0,7-mm-Butylblase"),
    region={"yellow": T("Yellow strips", "Gelbe Streifen"), "blue": T("Blue strips", "Blaue Streifen")},
    floorBone=T("Sand under the ball", "Sand unter dem Ball"),
    contactAnchor=T("Contact pole resting in the sand", "Kontaktpol im Sand"),
)
BEACH["decisions"] = {
    50: decisions("Beach volleyball", "Beachvolleyball", "4.3", "All eighteen stitched strips, twelve light (yellow) and six dark (blue), each drawn in its true position at every pose.", "Alle achtzehn genähten Streifen, zwölf helle (gelb) und sechs dunkle (blau), jeder in jeder Pose in seiner wahren Lage gezeichnet.", "The contact cap flattens in four slices of 7.5 mm (0.15 mm on paper each); nothing thinner is drawn.", "Die Kontaktkappe plattet in vier Scheiben von 7,5 mm ab (je 0,15 mm auf dem Papier); Dünneres wird nicht gezeichnet."),
    100: decisions("Beach volleyball", "Beachvolleyball", "2.1", "All eighteen strips in two tones.", "Alle achtzehn Streifen in zwei Tönen.", "The contact cap flattens in two slices of 15 mm (0.15 mm on paper each).", "Die Kontaktkappe plattet in zwei Scheiben von 15 mm ab (je 0,15 mm auf dem Papier)."),
    200: decisions("Beach volleyball", "Beachvolleyball", "1.07", "The round outline in one mean tone; the strips are 0.28 mm wide and are not drawn.", "Der runde Umriss in einem mittleren Ton; die Streifen sind 0,28 mm breit und werden nicht gezeichnet.", "The 30 mm squash is 0.15 mm on paper and is not drawn.", "Die Stauchung von 30 mm ist 0,15 mm auf dem Papier und wird nicht gezeichnet."),
    500: decisions("Beach volleyball", "Beachvolleyball", "0.43", "A filled dot of 0.43 mm in one mean tone.", "Ein gefüllter Punkt von 0,43 mm in einem mittleren Ton.", "Nothing below the whole ball can be printed.", "Nichts unterhalb des ganzen Balls ist druckbar."),
}
BEACH["volumeDecisions"] = {
    50: volume_decisions("Body, authored for 7.5 mm: eighteen strips as closed solids from the centre to the cover, the three strips of the bottom face cut flat 30 mm above the contact pole, and the cap slices that follow the press bone: four of 7.5 mm in the middle strip (weights 1, 0.75, 0.5, 0.25), three in each outer strip, whose first slice is 15 mm because the cover lies 3.6 mm above the pole there.", "Körper, für 7,5 mm gebaut: achtzehn Streifen als geschlossene Körper von der Mitte bis zur Hülle, die drei Streifen der Unterseite 30 mm über dem Kontaktpol eben abgeschnitten, und die Kappenscheiben, die dem Druckknochen folgen: vier von 7,5 mm im mittleren Streifen (Gewichte 1, 0,75, 0,5, 0,25), drei in jedem äußeren Streifen, deren erste Scheibe 15 mm misst, weil die Hülle dort 3,6 mm über dem Pol liegt."),
    100: volume_decisions("Body, authored for 15 mm: the eighteen strips with coarser facets and the cap slices: two of 15 mm in the middle strip (weights 1 and 0.5), one of 30 mm in each outer strip.", "Körper, für 15 mm gebaut: die achtzehn Streifen mit gröberen Facetten und die Kappenscheiben: zwei von 15 mm im mittleren Streifen (Gewichte 1 und 0,5), eine von 30 mm in jedem äußeren Streifen."),
    200: volume_decisions("Body, authored for 30 mm: the eighteen strips as rigid solids; the contact cap is merged into them and does not flatten.", "Körper, für 30 mm gebaut: die achtzehn Streifen als starre Körper; die Kontaktkappe ist mit ihnen verschmolzen und plattet nicht ab."),
    500: volume_decisions("Body, authored for 75 mm: two half balls, one per colour; the yellow strips cover two thirds of the real ball, the regions keep their true areas.", "Körper, für 75 mm gebaut: zwei Halbkugeln, eine je Farbe; die gelben Streifen bedecken zwei Drittel des realen Balls, die Regionen behalten ihre wahren Flächen."),
}
BEACH["thermalAssumptions"] = [
    T("Two passive surface regions, the yellow and the blue strips of the 0.1428 m2 sphere; the ball draws no power (0 W) and has no emitters.", "Zwei passive Oberflächenregionen, die gelben und die blauen Streifen der Kugel von 0,1428 m2; der Ball nimmt keine Leistung auf (0 W) und hat keine Emitter."),
    T("Reference case is a beach court on a hot summer afternoon (32 degrees, 850 W/m2, sand at 50 degrees): half of each colour is in the sun, the blue strips (absorptivity 0.78) run clearly warmer than the yellow ones (0.40), and the ball resting in the sand is heated through its contact patch. The warmed air inside raises the pressure; this is not modelled.", "Bezugsfall ist ein Beachfeld an einem heißen Sommernachmittag (32 Grad, 850 W/m2, Sand mit 50 Grad): die Hälfte jeder Farbe liegt in der Sonne, die blauen Streifen (Absorptionsgrad 0,78) werden deutlich wärmer als die gelben (0,40), und der im Sand liegende Ball wird über seine Kontaktfläche erwärmt. Die erwärmte Luft im Inneren erhöht den Druck; das ist nicht modelliert."),
]
BEACH["structureAssumptions"] = [
    T("The ball is a point mass of 0.270 kg at its centre. Resting, the sand carries its weight of 2.65 N at the contact pole. In flight there is no support: the poses in the air are ballistic.", "Der Ball ist eine Punktmasse von 0,270 kg in seiner Mitte. In Ruhe trägt der Sand sein Gewicht von 2,65 N am Kontaktpol. Im Flug gibt es kein Auflager: die Posen in der Luft sind ballistisch."),
    T("Contact forces are mean values of the momentum change over the contact time (spike: 0.27 kg x 22 m/s / 12 ms = 495 N; drop from 1 m onto sand: 0.27 kg x 5.96 m/s / 30 ms + weight = 56 N); the clips scale them with a half-sine whose peak is 1.571 times the mean. The squash is the geometric flattening of the contact cap, not a solved shell deformation.", "Kontaktkräfte sind Mittelwerte der Impulsänderung über die Kontaktzeit (Schmetterschlag: 0,27 kg x 22 m/s / 12 ms = 495 N; Fall aus 1 m in den Sand: 0,27 kg x 5,96 m/s / 30 ms + Gewicht = 56 N); die Clips skalieren sie mit einer Sinushalbwelle, deren Spitze das 1,571-fache des Mittelwerts ist. Die Stauchung ist die geometrische Abplattung der Kontaktkappe, keine berechnete Schalenverformung."),
]

CONFIGS = {"volleyball": INDOOR, "beach-volleyball": BEACH}
