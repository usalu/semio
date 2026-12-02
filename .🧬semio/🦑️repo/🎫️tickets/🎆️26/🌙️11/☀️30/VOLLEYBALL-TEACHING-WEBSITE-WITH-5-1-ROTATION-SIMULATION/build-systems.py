"""Writes 🗂️catalog/🔄️systems/{5-1,beach-2}/🔣️.json (handcrafted positions; texts are composed from the position facts so that every role in every rotation has its own explanation)."""
import json, glob, os
base = glob.glob("/Users/ueli/Documents/semio/🎓️teaching/*volleyball")[0]
def T(en, de): return {"en": en, "de": de}
def P(x, z): return {"x": x, "z": z}
def dump(path, doc):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf8").write(json.dumps(doc, ensure_ascii=False, indent=2) + "\n")
    print(path)

SRC = [
    {"id": "fivb-rules-2025", "title": T("FIVB Official Volleyball Rules 2025-2028", "FIVB Offizielle Volleyball-Spielregeln 2025-2028"), "publisher": "Fédération Internationale de Volleyball", "year": 2025, "edition": "2025-2028: Rule 7.4 positions (7.4.1 numbering, 7.4.2 relative positions, 7.4.3 feet decide; since 2025 only the receiving team must stand in rotational order), Rule 7.6 rotation, Rule 19 libero", "url": "https://www.fivb.com/wp-content/uploads/2025/01/FIVB-Volleyball_Rules2025_2028-EN-v05.pdf"},
    {"id": "fivb-beach-2025", "title": T("FIVB Official Beach Volleyball Rules 2025-2028", "FIVB Offizielle Beachvolleyball-Regeln 2025-2028"), "publisher": "Fédération Internationale de Volleyball", "year": 2025, "edition": "2025-2028: Rule 18.2.1 court switches every 7 points (sets 1-2) and 5 points (set 3)", "url": "https://www.fivb.com/wp-content/uploads/2025/02/FIVB-BeachVolleyball_Rules2025_2028-EN-v01.pdf"},
    {"id": "coaching-convention", "title": T("Common coaching conventions for the 5-1 system and beach hand signals", "Gängige Trainerkonventionen für das 5-1-System und Beach-Handzeichen"), "publisher": "Coaching practice (not normative)", "year": 2024, "edition": "Teams agree on their own variants; the data shows one widely used choice"},
]
ROLES = [
    ("S", "setter", T("Setter", "Zuspieler"), T("Runs the offence: second contact, sets the hitters.", "Leitet das Angriffsspiel: zweiter Ballkontakt, stellt die Angreifer.")),
    ("OPP", "opposite", T("Opposite", "Diagonalangreifer"), T("Stands opposite the setter and hits on the right side.", "Steht dem Zuspieler gegenüber und greift über rechts an.")),
    ("OH1", "outside", T("Outside hitter 1", "Außenangreifer 1"), T("Passes, hits on the left and defends.", "Nimmt an, greift links an und verteidigt.")),
    ("OH2", "outside", T("Outside hitter 2", "Außenangreifer 2"), T("Passes, hits on the left and defends.", "Nimmt an, greift links an und verteidigt.")),
    ("MB1", "middle", T("Middle blocker 1", "Mittelblocker 1"), T("Blocks in the middle and hits quick attacks.", "Blockt in der Mitte und spielt schnelle Angriffe.")),
    ("MB2", "middle", T("Middle blocker 2", "Mittelblocker 2"), T("Blocks in the middle and hits quick attacks.", "Blockt in der Mitte und spielt schnelle Angriffe.")),
    ("L", "libero", T("Libero", "Libero"), T("Back-row specialist who replaces the middle blocker in the back row.", "Hinterfeld-Spezialist, der den Mittelblocker in der Hinterreihe ersetzt.")),
]
ORDER = ["S", "OH1", "MB1", "OPP", "OH2", "MB2"]
KIND = {r[0]: r[1] for r in ROLES}
FRONT = {2, 3, 4}
ZN = {1: T("zone 1, back right", "Zone 1, hinten rechts"), 2: T("zone 2, front right", "Zone 2, vorne rechts"), 3: T("zone 3, front centre", "Zone 3, vorne Mitte"), 4: T("zone 4, front left", "Zone 4, vorne links"), 5: T("zone 5, back left", "Zone 5, hinten links"), 6: T("zone 6, back centre", "Zone 6, hinten Mitte")}
CONS = {1: [("behind", 2), ("right", 6)], 2: [("ahead", 1), ("right", 3)], 3: [("ahead", 6), ("left", 2), ("right", 4)], 4: [("ahead", 5), ("left", 3)], 5: [("behind", 4), ("left", 6)], 6: [("behind", 3), ("right", 5), ("left", 1)]}
REL = {"behind": ("further from the net than", "weiter vom Netz entfernt als"), "ahead": ("closer to the net than", "näher am Netz als"), "right": ("right of", "rechts von"), "left": ("left of", "links von")}

def lineup(k): return {z: ORDER[(z - k) % 6] for z in range(1, 7)}
def court(k, serve):
    lu = dict(lineup(k)); zone_of = {r: z for z, r in lu.items()}
    for mb in ("MB1", "MB2"):
        z = zone_of[mb]
        if z not in FRONT and not (serve and z == 1): lu[z] = "L"
    return lu

RECEIVE = {
    1: {"S": (-3.6, 4.2), "OH1": (-3.2, 2.6), "MB1": (-1.4, 0.2), "OPP": (-1.2, -3.8), "OH2": (-5.4, -3.0), "L": (-6.0, -0.4)},
    2: {"S": (-1.2, 3.6), "OH1": (-3.4, 0.6), "MB1": (-1.2, -3.8), "OPP": (-4.4, -4.0), "OH2": (-6.0, -1.8), "L": (-5.8, 1.8)},
    3: {"S": (-1.0, 0.8), "OH1": (-3.0, -3.0), "L": (-5.8, -2.6), "OPP": (-6.8, 0.2), "OH2": (-5.6, 3.0), "MB2": (-1.2, 3.8)},
    4: {"S": (-1.0, -1.0), "OH1": (-5.6, -2.6), "L": (-6.2, 0.4), "OPP": (-3.8, 4.2), "OH2": (-2.8, 3.0), "MB2": (-1.2, 1.0)},
    5: {"S": (-2.8, -4.0), "OH1": (-6.2, -1.2), "L": (-5.8, 2.4), "OPP": (-1.2, 3.8), "OH2": (-3.2, 0.8), "MB2": (-1.2, -3.4)},
    6: {"S": (-3.8, 1.6), "OH1": (-5.8, 3.4), "MB1": (-1.2, 3.8), "OPP": (-1.2, 0.0), "OH2": (-3.0, -3.0), "L": (-5.8, -2.6)},
}
SERVER = (-9.6, 3.4)
SETTER_PRE = (-3.4, 2.6)

SW = {
    "base-defense": {
        "setter-front": ((-0.7, 3.0), T("Right blocker", "Rechter Blocker"), T("Perimeter defence: setter and opposite own the right side. In the front row you block the right-side hitter together with the middle blocker.", "Perimeter-Abwehr: Zuspieler und Diagonalangreifer gehören die rechte Seite. In der Vorderreihe blockst du zusammen mit dem Mittelblocker den Angreifer auf rechts.")),
        "setter-back": ((-5.8, 3.8), T("Right-back defender", "Abwehr hinten rechts"), T("Perimeter defence: setter and opposite own the right side. In the back row you dig on the right line and release to the net the moment the ball is ours.", "Perimeter-Abwehr: Zuspieler und Diagonalangreifer gehören die rechte Seite. In der Hinterreihe verteidigst du rechts und startest zum Netz, sobald der Ball uns gehört.")),
        "opposite-front": ((-0.7, 3.0), T("Right blocker", "Rechter Blocker"), T("Perimeter defence: opposite and setter own the right side. In the front row you block the left-side hitter of the other team.", "Perimeter-Abwehr: Diagonalangreifer und Zuspieler gehören die rechte Seite. In der Vorderreihe blockst du den gegnerischen Angreifer auf links.")),
        "opposite-back": ((-5.8, 3.8), T("Right-back defender", "Abwehr hinten rechts"), T("Perimeter defence: opposite and setter own the right side. In the back row you dig on the right line and prepare the back-row attack.", "Perimeter-Abwehr: Diagonalangreifer und Zuspieler gehören die rechte Seite. In der Hinterreihe verteidigst du rechts und bereitest den Hinterfeldangriff vor.")),
        "outside-front": ((-0.7, -3.0), T("Left blocker", "Linker Blocker"), T("Outside hitters own the left side: in the front row you close the block next to the middle blocker.", "Außenangreifer gehört die linke Seite: In der Vorderreihe schließt du den Block neben dem Mittelblocker.")),
        "outside-back": ((-5.8, -3.8), T("Left-back defender", "Abwehr hinten links"), T("Outside hitters own the left side: in the back row you dig on the left line and are the first to cover the pipe.", "Außenangreifer gehört die linke Seite: In der Hinterreihe verteidigst du links und bist der Erste für das Pipe.")),
        "middle-front": ((-0.7, 0.0), T("Middle blocker", "Mittelblocker"), T("You are the centre of the block: read the setter and close the gap to the outside blocker.", "Du bist die Mitte des Blocks: Lies den Zuspieler und schließe die Lücke zum Außenblocker.")),
        "libero-back": ((-6.8, 0.0), T("Middle-back defender", "Abwehr hinten Mitte"), T("You cover the deepest and widest zone behind the block and call the balls that drop between the defenders.", "Du deckst die tiefste und breiteste Zone hinter dem Block und rufst die Bälle, die zwischen den Verteidigern fallen.")),
    },
    "transition": {
        "setter-front": ((-0.7, 1.5), T("Release to the target", "Start zum Zuspielziel"), T("As soon as the ball is ours you run to the setter target between zones 2 and 3.", "Sobald der Ball uns gehört, läufst du zum Zuspielziel zwischen den Zonen 2 und 3.")),
        "setter-back": ((-0.7, 1.5), T("Release to the target", "Start zum Zuspielziel"), T("From the back row you run to the net by the shortest legal path and arrive facing the pass.", "Aus der Hinterreihe läufst du auf dem kürzesten Weg zum Netz und kommst zum Pass gedreht an.")),
        "opposite-front": ((-3.8, 3.9), T("Approach start right", "Anlaufstart rechts"), T("Open up to the right sideline off the net so that the approach arrives at speed.", "Öffne dich zur rechten Seitenlinie weg vom Netz, damit der Anlauf mit Tempo ankommt.")),
        "opposite-back": ((-6.0, 3.4), T("Approach start D", "Anlaufstart D"), T("Start the back-row attack from behind the 3 m line so that you take off before the line.", "Starte den Hinterfeldangriff hinter der 3-m-Linie, damit du vor der Linie abspringst.")),
        "outside-front": ((-3.8, -4.0), T("Approach start left", "Anlaufstart links"), T("Open up to the left sideline off the net and begin the three-step approach when the pass is made.", "Öffne dich zur linken Seitenlinie weg vom Netz und beginne den Dreischrittanlauf, wenn der Pass gespielt ist.")),
        "outside-back": ((-6.5, -0.8), T("Approach start pipe", "Anlaufstart Pipe"), T("Open up behind the attack line in zone 6 and time the approach for a pipe set.", "Öffne dich hinter der Angriffslinie in Zone 6 und timee den Anlauf für ein Pipe-Zuspiel.")),
        "middle-front": ((-2.4, 0.5), T("Approach start quick", "Anlaufstart Schnellangriff"), T("Step off the net next to the setter target and be ready to jump before the set is released.", "Gehe neben dem Zuspielziel vom Netz weg und sei bereit, abzuspringen, bevor der Ball gestellt wird.")),
        "libero-back": ((-6.0, 0.0), T("Cover position", "Deckungsposition"), T("Stay deep and centred behind the hitters to dig the ball that the opposing block returns.", "Bleibe tief und zentral hinter den Angreifern, um den vom gegnerischen Block zurückgeprallten Ball zu verteidigen.")),
    },
    "attack": {
        "setter-front": ((-0.7, 1.5), T("Setter target", "Zuspielziel"), T("Be at the net between zones 2 and 3, 0.5 to 1 m off the net, so that you can set quick, front and back.", "Stehe am Netz zwischen den Zonen 2 und 3, 0,5 bis 1 m vom Netz, damit du schnell, vorne und hinten stellen kannst.")),
        "setter-back": ((-0.7, 1.5), T("Setter target", "Zuspielziel"), T("Be at the net between zones 2 and 3, 0.5 to 1 m off the net, so that you can set quick, front and back.", "Stehe am Netz zwischen den Zonen 2 und 3, 0,5 bis 1 m vom Netz, damit du schnell, vorne und hinten stellen kannst.")),
        "opposite-front": ((-1.5, 3.6), T("Right-side attack in zone 2", "Angriff rechts in Zone 2"), T("Attack from zone 2 with a wide approach; you are the main option when the pass is not perfect.", "Greife aus Zone 2 mit breitem Anlauf an; du bist die Hauptoption, wenn der Pass nicht perfekt ist.")),
        "opposite-back": ((-4.0, 3.4), T("Back-row attack D from zone 1", "Hinterfeldangriff D aus Zone 1"), T("Take off behind the 3 m line and land in front of it: a back-row attack from zone 1 gives the setter a fourth option.", "Springe hinter der 3-m-Linie ab und lande davor: Ein Hinterfeldangriff aus Zone 1 gibt dem Zuspieler eine vierte Option.")),
        "outside-front": ((-1.5, -3.6), T("Outside attack in zone 4", "Außenangriff in Zone 4"), T("Attack from zone 4 with the three-step approach; hit the ball in front of your hitting shoulder.", "Greife aus Zone 4 mit dem Dreischrittanlauf an; triff den Ball vor der Schlagschulter.")),
        "outside-back": ((-4.2, -0.6), T("Pipe attack from zone 6", "Pipe-Angriff aus Zone 6"), T("Take off behind the 3 m line in the middle of the court: the pipe pulls the middle blocker of the other team away from the quick attack.", "Springe hinter der 3-m-Linie in der Feldmitte ab: Das Pipe zieht den gegnerischen Mittelblocker vom Schnellangriff weg.")),
        "middle-front": ((-1.3, 0.8), T("Quick attack in zone 3", "Schnellangriff in Zone 3"), T("Jump with the setter's touch to hit the quick set close to the setter; even a decoy pulls blockers.", "Springe mit dem Kontakt des Zuspielers, um den schnellen Ball nahe beim Zuspieler zu schlagen; auch als Täuschung bindest du Blocker.")),
        "libero-back": ((-5.0, 0.0), T("Hitter coverage", "Angriffsabsicherung"), T("The libero may not attack a ball above the net: cover the hitter in the second line to dig a blocked ball.", "Der Libero darf einen Ball über Netzkante nicht angreifen: Sichere den Angreifer in der zweiten Linie, um geblockte Bälle zu verteidigen.")),
    },
}

def serve_formation(k):
    out = {}
    for zone, role in court(k, True).items():
        if zone == 1:
            out[role] = SERVER
        elif role == "S" and zone not in FRONT:
            out[role] = SETTER_PRE
        else:
            out[role] = SW["base-defense"][kind_row(role, zone)][0]
    return out

def kind_row(role, zone):
    k = KIND[role]
    return "libero-back" if k == "libero" else f"{k}-{'front' if zone in FRONT else 'back'}"

def place(x, z):
    d = (T("tight at the net", "dicht am Netz") if x > -2 else T("near the attack line", "nahe der Angriffslinie") if x > -4 else T("deep in the court", "tief im Feld"))
    s = (T("on the left", "links") if z < -1.5 else T("on the right", "rechts") if z > 1.5 else T("in the centre", "in der Mitte"))
    return T(f"{d['en']} {s['en']}", f"{d['de']} {s['de']}")

def cons(zone, lu):
    parts = [(REL[r][0], REL[r][1], lu[n], n) for r, n in CONS[zone]]
    return T("; ".join(f"{a} {role} (zone {n})" for a, _, role, n in parts), "; ".join(f"{b} {role} (Zone {n})" for _, b, role, n in parts))

def rowname(zone): return T("front row", "Vorderreihe") if zone in FRONT else T("back row", "Hinterreihe")
LEAD = {
    "S": T("As the setter you stay out of the pass so that you can release to the net the moment the server hits the ball.", "Als Zuspieler nimmst du nicht an, damit du in dem Moment zum Netz starten kannst, in dem der Aufschläger den Ball trifft."),
    "OPP": T("As the opposite you stay out of the pass and keep your energy for the attack.", "Als Diagonalangreifer nimmst du nicht an und sparst deine Kraft für den Angriff."),
    "MB1": T("As a middle blocker you do not pass; you stay near the net, ready for the quick attack.", "Als Mittelblocker nimmst du nicht an; du bleibst nahe am Netz, bereit für den Schnellangriff."),
    "MB2": T("As a middle blocker you do not pass; you stay near the net, ready for the quick attack.", "Als Mittelblocker nimmst du nicht an; du bleibst nahe am Netz, bereit für den Schnellangriff."),
    "OH1": T("You are one of the three passers (OH1, OH2 and the libero): you take the serve and pass to the setter target.", "Du bist einer der drei Annehmer (OH1, OH2 und Libero): Du nimmst den Aufschlag an und spielst zum Zuspielziel."),
    "OH2": T("You are one of the three passers (OH1, OH2 and the libero): you take the serve and pass to the setter target.", "Du bist einer der drei Annehmer (OH1, OH2 und Libero): Du nimmst den Aufschlag an und spielst zum Zuspielziel."),
    "L": T("You are one of the three passers (OH1, OH2 and the libero) and replace the back-row middle blocker: you take the serve and pass to the setter target.", "Du bist einer der drei Annehmer (OH1, OH2 und Libero) und ersetzt den Mittelblocker in der Hinterreihe: Du nimmst den Aufschlag an und spielst zum Zuspielziel."),
}

def receive_why(k, role, zone, lu, at):
    nxt = SW["attack"][kind_row(role, zone)][1]
    pl = place(*at)
    return T(f"{ZN[zone]['en'].capitalize()}, {pl['en']}. {LEAD[role]['en']} Legal at the serve of the opponent: {cons(zone, lu)['en']}. Then: {nxt['en']}.",
             f"{ZN[zone]['de']}, {pl['de']}. {LEAD[role]['de']} Regelkonform beim gegnerischen Aufschlag: {cons(zone, lu)['de']}. Danach: {nxt['de']}.")

def serve_why(k, role, zone, lu, at, server):
    if server:
        extra = T(" The libero replaces you after the serve." if role in ("MB1", "MB2") else "", " Der Libero ersetzt dich nach dem Aufschlag." if role in ("MB1", "MB2") else "")
        target = SW["base-defense"]["libero-back" if role in ("MB1", "MB2") else kind_row(role, 1)][1]
        return T(f"Zone 1, behind the end line. You serve. After the serve you run to: {target['en']}.{extra['en']}",
                 f"Zone 1, hinter der Grundlinie. Du schlägst auf. Nach dem Aufschlag läufst du zu: {target['de']}.{extra['de']}")
    pl = place(*at)
    free = T("The serving team is free (FIVB 2025-2028, rule 7.4: only the receiving team must stand in rotational order), so you wait where you will defend.", "Die aufschlagende Mannschaft ist frei (FIVB 2025-2028, Regel 7.4: nur die annehmende Mannschaft muss in Rotationsordnung stehen), also wartest du dort, wo du verteidigst.")
    if role == "S":
        return T(f"{ZN[zone]['en'].capitalize()}, {pl['en']}. {free['en']} As the setter you are already releasing toward the setter target. Then: {SW['transition']['setter-back'][1]['en']}.",
                 f"{ZN[zone]['de']}, {pl['de']}. {free['de']} Als Zuspieler startest du schon in Richtung Zuspielziel. Danach: {SW['transition']['setter-back'][1]['de']}.")
    nxt = SW["base-defense"][kind_row(role, zone)][1]
    return T(f"{ZN[zone]['en'].capitalize()}, {pl['en']}. {free['en']} Your place: {nxt['en']}.",
             f"{ZN[zone]['de']}, {pl['de']}. {free['de']} Dein Platz: {nxt['de']}.")

rotations = []
for k in (1, 6, 5, 4, 3, 2):
    lu = lineup(k)
    rotations.append({
        "id": k, "name": f"S{k}",
        "lineup": {str(z): lu[z] for z in range(1, 7)},
        "receive": {r: P(*p) for r, p in RECEIVE[k].items()},
        "serve": {r: P(*p) for r, p in serve_formation(k).items()},
        "why": {
            "receive": {r: receive_why(k, r, {v: z for z, v in court(k, False).items()}[r], court(k, False), p) for r, p in RECEIVE[k].items()},
            "serve": {r: serve_why(k, r, {v: z for z, v in court(k, True).items()}[r], court(k, True), p, {v: z for z, v in court(k, True).items()}[r] == 1) for r, p in serve_formation(k).items()},
        },
    })
rotations.sort(key=lambda r: r["id"])

switches = {ph: {key: {"at": P(*v[0]), "name": v[1], "why": v[2]} for key, v in tbl.items()} for ph, tbl in SW.items()}
five1 = {
    "schema": "semio.volleyball.rotation/v1", "sources": SRC,
    "system": {
        "id": "5-1", "discipline": "indoor", "court": "indoor",
        "title": T("5-1 system", "5-1-System"),
        "summary": T("One setter, one opposite, two outside hitters, two middle blockers and a libero. The setter always sets, in the front row as a third attacker, in the back row as a pure setter. The libero replaces the back-row middle blocker and passes with both outside hitters (3-passer receive).", "Ein Zuspieler, ein Diagonalangreifer, zwei Außenangreifer, zwei Mittelblocker und ein Libero. Der Zuspieler stellt immer, in der Vorderreihe als dritter Angreifer, in der Hinterreihe als reiner Zuspieler. Der Libero ersetzt den Mittelblocker in der Hinterreihe und nimmt mit beiden Außenangreifern an (Dreier-Annahme)."),
        "roles": [{"id": i, "kind": kd, "name": n, "job": j} for i, kd, n, j in ROLES],
        "zoneOrder": ORDER,
        "libero": {"role": "L", "replaces": ["MB1", "MB2"], "rows": ["back"], "serves": False},
        "rotations": rotations, "switches": switches,
        "sources": ["fivb-rules-2025", "coaching-convention"],
    },
}
dump(os.path.join(base, "🗂️catalog", "🔄️systems", "5-1", "🔣️.json"), five1)

BROLES = [("P1", "player", T("Player 1", "Spieler 1"), T("One of the two players: serves in turn, blocks or defends.", "Einer der zwei Spieler: schlägt abwechselnd auf, blockt oder verteidigt.")),
          ("P2", "player", T("Player 2", "Spieler 2"), T("The partner: serves in turn, blocks or defends.", "Der Partner: schlägt abwechselnd auf, blockt oder verteidigt."))]
def brot(r):
    o = "P2" if r == 1 else "P1"; s = f"P{r}"
    names = {s: T(f"P{r}", f"P{r}"), o: T(o, o)}
    return {
        "id": r, "name": f"P{r}",
        "receive": {"P1": P(-5.4, -2.0), "P2": P(-5.4, 2.0)},
        "serve": {s: P(-8.6, 2.0), o: P(-0.9, 0.0)},
        "why": {
            "receive": {
                "P1": T(f"You own the left half of the court, about 5.4 m behind the net: call the ball early, pass to the setter target 1 m off the net and then attack. Your partner owns the right half. {'If we win the rally you serve next.' if r == 1 else 'If we win the rally your partner serves next.'}", f"Dir gehört die linke Feldhälfte, etwa 5,4 m hinter dem Netz: Rufe den Ball früh, spiele zum Zuspielziel 1 m vom Netz und greife dann an. Deinem Partner gehört die rechte Hälfte. {'Gewinnen wir den Ballwechsel, schlägst du als Nächster auf.' if r == 1 else 'Gewinnen wir den Ballwechsel, schlägt dein Partner als Nächster auf.'}"),
                "P2": T(f"You own the right half of the court, about 5.4 m behind the net: call the ball early, pass to the setter target 1 m off the net and then attack. Your partner owns the left half. {'If we win the rally you serve next.' if r == 2 else 'If we win the rally your partner serves next.'}", f"Dir gehört die rechte Feldhälfte, etwa 5,4 m hinter dem Netz: Rufe den Ball früh, spiele zum Zuspielziel 1 m vom Netz und greife dann an. Deinem Partner gehört die linke Hälfte. {'Gewinnen wir den Ballwechsel, schlägst du als Nächster auf.' if r == 2 else 'Gewinnen wir den Ballwechsel, schlägt dein Partner als Nächster auf.'}"),
            },
            "serve": {
                s: T("You serve from the service zone behind the end line. After the serve you run in as defender behind your blocker.", "Du schlägst aus der Aufschlagzone hinter der Grundlinie auf. Nach dem Aufschlag läufst du als Abwehrspieler hinter deinen Blocker."),
                o: T("You stand at the net as blocker and give your partner a hand signal behind your back before the serve (see the signals); after the serve you block at the net.", "Du stehst als Blocker am Netz und gibst deinem Partner vor dem Aufschlag ein Handzeichen hinter dem Rücken (siehe Handzeichen); nach dem Aufschlag blockst du am Netz."),
            },
        },
    }
bsw = {
    "base-defense": {
        "blocker": ((-0.8, 0.0), T("Blocker", "Blocker"), T("You block at the net and take the line or the angle as signalled; the signal tells your partner what is open behind you.", "Du blockst am Netz und nimmst Linie oder Diagonale, wie signalisiert; das Zeichen sagt deinem Partner, was hinter dir offen ist.")),
        "defender": ((-5.8, 0.0), T("Defender", "Abwehrspieler"), T("You dig behind the block: cover what the block leaves open and call the ball that falls short of you.", "Du verteidigst hinter dem Block: Decke ab, was der Block offenlässt, und rufe den Ball, der vor dir fällt.")),
    },
    "transition": {
        "setter": ((-1.2, 0.6), T("Release to set", "Start zum Zuspiel"), T("The partner of the player who touched the ball first moves to the net to set.", "Der Partner des Spielers, der den Ball zuerst berührt hat, läuft zum Netz, um zu stellen.")),
        "hitter": ((-4.2, -1.8), T("Approach start", "Anlaufstart"), T("After the pass or the dig you step off the net and start the approach so that you arrive at speed.", "Nach Annahme oder Abwehr gehst du vom Netz weg und startest den Anlauf, damit du mit Tempo ankommst.")),
    },
    "attack": {
        "setter": ((-1.0, 0.6), T("Set", "Zuspiel"), T("Set the ball 0.5 to 1 m off the net to the hitter; in beach volleyball a hand set is judged strictly, so use the bump set when the pass is low.", "Spiele den Ball 0,5 bis 1 m vom Netz zum Angreifer; im Beachvolleyball wird das Pritschen streng beurteilt, also baggere, wenn der Pass tief ist.")),
        "hitter": ((-1.5, -1.6), T("Attack", "Angriff"), T("Hit hard only if the block is not ready; otherwise place the ball or play a shot into the open court.", "Schlage nur hart, wenn der Block nicht bereit ist; sonst platziere den Ball oder spiele einen Lob ins freie Feld.")),
    },
}
beach = {
    "schema": "semio.volleyball.rotation/v1", "sources": [s for s in SRC if s["id"] in ("fivb-beach-2025", "coaching-convention")],
    "system": {
        "id": "beach-2", "discipline": "beach", "court": "beach",
        "title": T("Beach pair", "Beach-Paar"),
        "summary": T("Two players, no substitutions, no zones. The players alternate serving; one blocks at the net while the other defends. In serve receive the court is split between the two players. The sides are switched after every 7 points (sets 1 and 2) and every 5 points (set 3).", "Zwei Spieler, keine Wechsel, keine Zonen. Die Spieler schlagen abwechselnd auf; einer blockt am Netz, der andere verteidigt. In der Annahme wird das Feld zwischen den beiden aufgeteilt. Die Seiten werden nach jeweils 7 Punkten (Satz 1 und 2) und 5 Punkten (Satz 3) gewechselt."),
        "roles": [{"id": i, "kind": kd, "name": n, "job": j} for i, kd, n, j in BROLES],
        "rotations": [brot(1), brot(2)],
        "switches": {ph: {key: {"at": P(*v[0]), "name": v[1], "why": v[2]} for key, v in tbl.items()} for ph, tbl in bsw.items()},
        "sideSwitch": {"everyPointsSets1And2": 7, "everyPointsDecidingSet": 5},
        "signals": [
            {"id": "line", "gesture": T("One finger behind the back", "Ein Finger hinter dem Rücken"), "meaning": T("I block the line; you defend the angle (cross court).", "Ich blocke die Linie; du verteidigst die Diagonale.")},
            {"id": "angle", "gesture": T("Two fingers behind the back", "Zwei Finger hinter dem Rücken"), "meaning": T("I block the angle (cross court); you defend the line.", "Ich blocke die Diagonale; du verteidigst die Linie.")},
            {"id": "no-block", "gesture": T("Closed fist behind the back", "Geschlossene Faust hinter dem Rücken"), "meaning": T("I do not block: I drop off the net and we defend the whole court.", "Ich blocke nicht: Ich gehe vom Netz weg und wir verteidigen das ganze Feld.")},
            {"id": "read", "gesture": T("Open hand behind the back", "Offene Hand hinter dem Rücken"), "meaning": T("Read block: I decide with the set whether to block line or angle; you adapt late.", "Read-Block: Ich entscheide mit dem Zuspiel, ob ich Linie oder Diagonale blocke; du passt dich spät an.")},
        ],
        "sources": ["fivb-beach-2025", "coaching-convention"],
    },
}
dump(os.path.join(base, "🗂️catalog", "🔄️systems", "beach-2", "🔣️.json"), beach)
