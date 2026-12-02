"""🛠 One-shot patch of `rules.py` to the FIVB 2025-2028 texts (verification in `📝️rules-verification.md`)."""
import json, re
from pathlib import Path

P = Path(__file__).with_name("rules.py")
src = P.read_text()
cut = src.index("\nbeach = [")
ns = {}
exec(src[: src.index("\nindoor = [")], ns)
r = ns["r"]


def load(block):
    out = {}
    for ln in block.splitlines():
        m = re.match(r'\s+r\("([^"]+)"', ln)
        if m:
            out[m.group(1)] = (ln, eval(ln.strip().rstrip(","), {"r": r, "T": ns["T"]}))
    return out


def fmt(o):
    a = (o["title"]["en"], o["title"]["de"]); b = (o["explanation"]["en"], o["explanation"]["de"])
    s = f'        r({o["id"]!r}, {a!r}, {b!r}, {o["rule"]!r}' + (f', {o["scene"]!r}' if "scene" in o else "") + "),"
    return s.replace("'", '"') if False else s


def patch(block, changes, adds, renames=None):
    cur = load(block)
    lines = block.splitlines()
    res = []
    for ln in lines:
        m = re.match(r'\s+r\("([^"]+)"', ln)
        if not m:
            res.append(ln); continue
        i = m.group(1)
        o = cur[i][1]
        if i in changes:
            c = changes[i]
            if "id" in c: o["id"] = c["id"]
            if "title" in c: o["title"] = {"en": c["title"][0], "de": c["title"][1]}
            if "rule" in c: o["rule"] = c["rule"]
            if "expl" in c: o["explanation"] = {"en": c["expl"][0], "de": c["expl"][1]}
            if "scene" in c: o["scene"] = c["scene"]
        res.append(fmt(o))
        for a in adds.get(i, []):
            res.append(fmt({"id": a[0], "title": {"en": a[1][0], "de": a[1][1]}, "explanation": {"en": a[2][0], "de": a[2][1]}, "rule": a[3], **({"scene": a[4]} if len(a) > 4 else {})}))
    return "\n".join(res)


I = {
 "lines-and-zones": dict(expl=("Lines are 5 cm wide and belong to the court (a ball touching a line is in). The rear edge of the attack line is 3 m from the axis of the centre line and marks the front zone.",
   "Die Linien sind 5 cm breit und gehören zum Feld (ein Ball, der eine Linie berührt, ist im Feld). Die Hinterkante der Angriffslinie liegt 3 m von der Mittellinienachse entfernt und begrenzt die Vorderzone."), rule="1.3.4"),
 "antennae": dict(expl=("Two flexible antennae, 1.80 m long, stand at the outer edge of the side bands above the sidelines and laterally delimit the crossing space. The ball must cross the net plane between them; touching an antenna makes the ball out.",
   "Zwei flexible Antennen von 1,80 m Länge stehen am äußeren Rand der Seitenbänder über den Seitenlinien und begrenzen den Überquerungsraum seitlich. Der Ball muss die Netzebene zwischen ihnen überqueren; eine Berührung der Antenne macht den Ball aus.")),
 "ball-spec": dict(expl=("The ball is spherical, 65 to 67 cm around and 260 to 280 g, with an inside pressure of 0.30 to 0.325 kg/cm² (4.26 to 4.61 psi).",
   "Der Ball ist kugelförmig, hat 65 bis 67 cm Umfang, wiegt 260 bis 280 g und hat einen Innendruck von 0,30 bis 0,325 kg/cm² (4,26 bis 4,61 psi).")),
 "side-out": dict(rule="7.6.2"),
 "team-composition": dict(rule="4.1.1", expl=("Six players are on the court, three in the front row and three in the back row. A team consists of up to 12 players (14 in FIVB senior competitions), including up to two liberos.",
   "Sechs Spieler stehen auf dem Feld, drei in der Vorderreihe und drei in der Hinterreihe. Eine Mannschaft besteht aus bis zu 12 Spielern (14 im FIVB-Spielbetrieb der Senioren), darunter bis zu zwei Liberos.")),
 "positions": dict(rule="7.4.1"),
 "overlap": dict(rule="7.4.2", expl=("At the moment of the service hit the receiving team must stand in its rotational order: each back-row player further from the net than the front-row player in front of him, and each row in left-to-right order, judged by the feet. The serving team is free to stand anywhere on its own court. After the service hit all players of both teams may move freely.",
   "Im Moment des Aufschlagkontakts muss die annehmende Mannschaft in Rotationsreihenfolge stehen: jeder Hinterspieler weiter vom Netz entfernt als der Vorderspieler vor ihm, und jede Reihe in der Reihenfolge von links nach rechts, beurteilt nach den Füßen. Die aufschlagende Mannschaft darf sich auf ihrem Feld frei aufstellen. Nach dem Aufschlagkontakt dürfen sich alle Spieler beider Mannschaften frei bewegen.")),
 "positional-fault": dict(expl=("A positional fault (Stellungsfehler) is a receiving-team player out of position at the service hit; a rotational fault is a service not made in the rotational order (Rule 7.7). Both give the opponent a point and the serve.",
   "Ein Stellungsfehler liegt vor, wenn ein Spieler der annehmenden Mannschaft beim Aufschlagkontakt nicht in der richtigen Position steht; ein Rotationsfehler, wenn der Aufschlag nicht in der Rotationsreihenfolge erfolgt (Regel 7.7). Beides gibt dem Gegner einen Punkt und den Aufschlag.")),
 "service-order": dict(expl=("The server is the back-right player (position 1). He serves until his team loses a rally; then the opponent serves and rotates one position clockwise.",
   "Aufschläger ist der Spieler hinten rechts (Position 1). Er schlägt auf, bis seine Mannschaft einen Ballwechsel verliert; dann schlägt der Gegner auf und rotiert eine Position im Uhrzeigersinn.")),
 "service-toss": dict(rule="12.4.1", expl=("The ball is hit with one hand or any part of the arm after being tossed or released from the hand(s). Only one toss or release is allowed; moving or dribbling the ball in the hands is permitted.",
   "Der Ball wird mit einer Hand oder einem beliebigen Teil des Arms geschlagen, nachdem er aus der Hand (den Händen) geworfen oder losgelassen wurde. Nur ein Wurf oder Loslassen ist erlaubt; den Ball in den Händen zu bewegen oder zu tippen ist erlaubt.")),
 "service-zone": dict(rule="12.4.3", expl=("The server hits from the 9 m wide service zone behind the end line. At the moment of the hit, or of the take-off for a jump serve, he must not touch the court (end line included) or the floor outside the zone. After the hit he may land inside the court.",
   "Der Aufschläger schlägt in der 9 m breiten Aufschlagzone hinter der Grundlinie. Im Moment des Schlags oder des Absprungs beim Sprungaufschlag darf er weder das Feld (Grundlinie eingeschlossen) noch den Boden außerhalb der Zone berühren. Nach dem Schlag darf er im Feld landen.")),
 "service-net": dict(rule="12.6.2", expl=("A serve that touches the net but still crosses the net plane completely through the crossing space stays in play (net serve). It is a fault if it touches a teammate, goes out or over a screen, or fails to cross completely through the crossing space.",
   "Ein Aufschlag, der das Netz berührt, die Netzebene aber trotzdem vollständig im Überquerungsraum überquert, bleibt im Spiel (Netzaufschlag). Ein Fehler liegt vor, wenn er einen Mitspieler berührt, aus geht, über eine Sichtblockade fliegt oder den Überquerungsraum nicht vollständig durchquert.")),
 "service-screen": dict(expl=("Players of the serving team must not hide the server or the flight of the ball by waving arms, jumping or moving sideways, or by standing grouped. No player of the serving team may raise the hands above the head during the serve until the ball has passed the net; the first referee may warn through the captain.",
   "Spieler der aufschlagenden Mannschaft dürfen den Aufschläger und die Ballflugbahn nicht durch Armbewegungen, Springen, seitliches Bewegen oder dichtes Gruppieren verdecken. Beim Aufschlag darf kein Spieler der aufschlagenden Mannschaft die Hände über den Kopf heben, bis der Ball das Netz passiert hat; der 1. Schiedsrichter darf über den Spielführer verwarnen.")),
 "no-two-in-a-row": dict(rule="9.1.1", expl=("A player may not hit the ball twice in succession. Exceptions: consecutive contacts of the block in one action, the first team hit when the contacts happen in one action, and the first hit after a block, which any player including the blocker may play.",
   "Ein Spieler darf den Ball nicht zweimal hintereinander berühren. Ausnahmen: aufeinanderfolgende Berührungen beim Block in einer Aktion, die erste Mannschaftsberührung, wenn die Kontakte in einer Aktion erfolgen, und die erste Berührung nach dem Block, die jeder Spieler einschließlich des Blockspielers spielen darf.")),
 "catch-throw": dict(rule="9.3.3", expl=("The ball must be hit: it may rebound in any direction but must not be caught and/or thrown. A ball that comes to rest in the hands or is carried does not rebound from the hit and is a catch.",
   "Der Ball muss geschlagen werden: Er darf in jede Richtung abprallen, aber nicht gefangen und/oder geworfen werden. Ein Ball, der in den Händen liegen bleibt oder getragen wird, prallt nicht ab und ist ein Fangfehler.")),
 "double-contact": dict(rule="9.3.4"),
 "block-not-counted": dict(rule="14.4.1"),
 "ball-in-out": dict(rule="8.4", expl=("The ball is in if any part of it touches the court, lines included (8.3). It is out when it lands completely outside the lines, touches an object outside the court, the ceiling or a person out of play, touches the antennae, ropes, posts or the net outside the side bands, crosses the net plane outside the crossing space, or crosses completely under the net.",
   "Der Ball ist im Feld, wenn irgendein Teil von ihm das Feld einschließlich der Linien berührt (8.3). Er ist aus, wenn er vollständig außerhalb der Linien landet, einen Gegenstand außerhalb des Feldes, die Decke oder eine Person außerhalb des Spiels berührt, Antennen, Seile, Pfosten oder das Netz außerhalb der Seitenbänder berührt, die Netzebene außerhalb des Überquerungsraums überquert oder vollständig unter dem Netz durchfliegt.")),
 "net-touch": dict(rule="11.3.1", expl=("Contact with the net between the antennae, or with an antenna, during the action of playing the ball is a fault; the action includes take-off, hit or attempt and a safe landing. Touching the net outside the antennae, or the posts and ropes, is no fault unless it interferes with play.",
   "Eine Berührung des Netzes zwischen den Antennen oder einer Antenne während der Aktion des Ballspielens ist ein Fehler; die Aktion umfasst Absprung, Schlag (oder Versuch) und sicheres Landen. Das Netz außerhalb der Antennen sowie Pfosten und Seile zu berühren ist kein Fehler, solange es das Spiel nicht beeinflusst.")),
 "centre-line": dict(rule="11.2.2"),
 "reach-over-net": dict(rule="11.1.1", expl=("In blocking, a player may touch the ball beyond the net if he does not interfere with the opponent's play before the opponent's attack hit. After an attack hit, a player may pass the hand beyond the net if the initial contact was made in his own playing space and the ball is not caught or thrown.",
   "Beim Block darf ein Spieler den Ball jenseits des Netzes berühren, wenn er das gegnerische Spiel vor dem Angriffsschlag nicht stört. Nach einem Angriffsschlag darf ein Spieler die Hand über das Netz führen, wenn der erste Kontakt im eigenen Spielraum erfolgte und der Ball nicht gefangen oder geworfen wird.")),
 "antenna-fault": dict(rule="10.1.1", expl=("The ball sent to the opponent must cross the net plane within the crossing space, limited by the top of the net, the antennae with their imaginary extension and the ceiling. A ball that crosses outside the antennae or touches an antenna is out, and the team that played it loses the rally.",
   "Der zum Gegner gespielte Ball muss die Netzebene im Überquerungsraum überqueren, der von der Netzoberkante, den Antennen samt gedachter Verlängerung und der Decke begrenzt wird. Ein Ball, der außerhalb der Antennen überquert oder eine Antenne berührt, ist aus; die Mannschaft, die ihn gespielt hat, verliert den Ballwechsel.")),
 "back-row-attack": dict(rule="13.2.2"),
 "setter-dump": dict(rule="13.3.3", expl=("A back-row player (for instance the setter) in the front zone may play the ball overhand to a teammate, but he must not complete an attack hit while the ball is entirely higher than the top of the net. Pushing it over the net from there is a fault; a front-row setter may dump at any height.",
   "Ein Hinterfeldspieler (zum Beispiel der Zuspieler) in der Vorderzone darf den Ball mit den Fingern zu einem Mitspieler spielen, darf aber keinen Angriffsschlag vollenden, solange der Ball ganz höher als die Netzoberkante ist. Ihn von dort über das Netz zu drücken ist ein Fehler; ein Vorderspieler als Zuspieler darf in jeder Höhe überspielen.")),
 "attack-on-serve": dict(rule="13.2.4", expl=("No player may complete an attack hit on the opponent's serve when the ball is in the front zone and entirely higher than the top of the net.",
   "Kein Spieler darf einen Angriffsschlag auf den gegnerischen Aufschlag vollenden, wenn sich der Ball in der Vorderzone befindet und ganz höher als die Netzoberkante ist.")),
 "libero-role": dict(rule="19.3.1", expl=("The libero is a defensive specialist in a differently coloured uniform. He may replace any back-row player, plays only as a back-row player, and may not serve, block or attempt to block.",
   "Der Libero ist ein Abwehrspezialist im andersfarbigen Trikot. Er darf jeden Hinterspieler ersetzen, spielt nur als Hinterspieler und darf weder aufschlagen noch blocken noch einen Blockversuch machen.")),
 "libero-replacement": dict(rule="19.3.2", expl=("Libero replacements are unlimited and not counted as substitutions, but need a completed rally between two replacements. The acting libero can be replaced only by the regular replacement player of that position or by the second libero, through the libero replacement zone.",
   "Liberowechsel sind unbegrenzt und zählen nicht als Auswechslung, brauchen aber einen vollständigen Ballwechsel dazwischen. Der Libero auf dem Feld darf nur vom regulären Ersatzspieler dieser Position oder vom zweiten Libero ersetzt werden, und zwar über die Liberowechselzone.")),
 "libero-no-attack": dict(rule="19.3.1.2"),
 "libero-overhand-set": dict(rule="19.3.1.4", expl=("If the libero sets overhand with the fingers from his front zone, no player may complete an attack hit while the ball is entirely higher than the top of the net. The same action from outside the front zone, or a forearm set, is not restricted.",
   "Spielt der Libero in seiner Vorderzone mit den Fingern zu, darf kein Spieler einen Angriffsschlag vollenden, solange der Ball ganz höher als die Netzoberkante ist. Dieselbe Aktion außerhalb der Vorderzone oder ein Zuspiel mit den Unterarmen ist nicht eingeschränkt.")),
 "libero-serve": dict(rule="19.3.1.3", expl=("The libero may not serve in the FIVB rules. National leagues may allow it, so check the league rules.",
   "Nach den FIVB-Regeln darf der Libero nicht aufschlagen. Nationale Ligen können es erlauben; die Ligaregeln prüfen.")),
 "time-outs": dict(rule="15.4.1", expl=("Each team may request two time-outs of 30 seconds per set (15.1, 15.4.1). Technical time-outs are not part of the playing rules; competition regulations may add them.",
   "Jede Mannschaft darf pro Satz zwei Auszeiten zu 30 Sekunden verlangen (15.1, 15.4.1). Technische Auszeiten gehören nicht zu den Spielregeln; Wettbewerbsreglemente können sie vorsehen.")),
 "substitutions": dict(rule="15.6.1"),
 "deciding-set-court-change": dict(rule="18.2.2"),
}
I_ADD = {
 "overlap": [("serving-team-free", ("Serving Team Is Free", "Aufschlagende Mannschaft frei"),
   ("Since 2025-2028 only the receiving team has to stand in rotational order at the service hit. The serving team may occupy any position on its own court, so the setter may stand where the attack needs her.",
    "Seit 2025-2028 muss beim Aufschlagkontakt nur die annehmende Mannschaft in Rotationsreihenfolge stehen. Die aufschlagende Mannschaft darf auf ihrem Feld beliebige Positionen einnehmen, der Zuspieler kann also dort stehen, wo der Angriff ihn braucht."),
   "7.4", {"kind": "overlap", "system": "5-1", "rotation": 1, "phase": "serve"})],
 "double-contact": [("extended-contact", ("Simultaneous Contact at the Net", "Gleichzeitige Berührung am Netz"),
   ("When two opponents touch the ball simultaneously over the net and the ball stays in play, the receiving team gets three new hits. Since 2025 play also continues when an extended contact is completed above the opponent's court.",
    "Berühren zwei Gegner den Ball gleichzeitig über dem Netz und bleibt er im Spiel, hat die annehmende Mannschaft wieder drei Berührungen. Seit 2025 geht das Spiel auch weiter, wenn eine verlängerte Berührung über dem gegnerischen Feld beendet wird."),
   "9.1.2")],
 "antenna-fault": [("external-space", ("Playing Back From the External Space", "Rückspiel aus dem Außenraum"),
   ("Only a ball from the team's first hit that crossed the net plane through the external space may be played back, and it must return through the external space on the same side without the player touching the opponent's court. A second or third hit crossing the plane outside the antennae is out at once (new in 2025).",
    "Nur ein Ball aus der ersten Mannschaftsberührung, der die Netzebene durch den Außenraum überquert hat, darf zurückgespielt werden; er muss auf derselben Seite wieder durch den Außenraum zurück, ohne dass der Spieler das gegnerische Feld berührt. Ein Ball der zweiten oder dritten Berührung, der die Netzebene außerhalb der Antennen überquert, ist sofort aus (neu 2025)."),
   "10.1.2")],
}
B = {
 "court-size": dict(rule="1.1.1"),
 "sand": dict(rule="1.2.1", expl=("The sand is levelled and as flat and uniform as possible, free of rocks, shells and anything that can cut or injure; in FIVB competitions it is at least 40 cm deep. The depth of sand shapes how jumps and runs feel and how much power players can build.",
   "Der Sand ist eben und möglichst flach und gleichmäßig, frei von Steinen, Muscheln und allem, was verletzen kann; in FIVB-Wettbewerben ist er mindestens 40 cm tief. Die Sandtiefe beeinflusst Sprung und Lauf und damit die Kraftentfaltung.")),
 "no-antennae": dict(id="antennae", rule="2.4", title=("Antennae and the External Space", "Antennen und Außenraum"), expl=("A beach net has antennae like the indoor net and the ball must cross within the crossing space. Only a ball from the first hit that crossed through the external space may be played back, and only through the external space on the same side. A second or third hit crossing outside the antennae is out (new in 2025).",
   "Auch das Beachnetz hat Antennen, und der Ball muss im Überquerungsraum überqueren. Nur ein Ball aus der ersten Berührung, der durch den Außenraum überquert hat, darf zurückgespielt werden, und nur durch den Außenraum auf derselben Seite. Ein Ball der zweiten oder dritten Berührung, der außerhalb der Antennen überquert, ist aus (neu 2025).")),
 "ball-spec": dict(expl=("The ball is larger and softer than the indoor ball: 66 to 68 cm around, 260 to 280 g, inside pressure 0.175 to 0.225 kg/cm². Wind affects it more.",
   "Der Ball ist größer und weicher als der Hallenball: 66 bis 68 cm Umfang, 260 bis 280 g, Innendruck 0,175 bis 0,225 kg/cm². Der Wind beeinflusst ihn stärker.")),
 "two-players": dict(rule="4.1.1"),
 "no-rotation": dict(rule="7.4.1", expl=("Beach has no determined positions and no positional faults; players may stand anywhere on their court. Only the service order must be kept for the whole set.",
   "Im Beach gibt es keine festen Positionen und keine Stellungsfehler; die Spieler dürfen überall in ihrem Feld stehen. Nur die Aufschlagreihenfolge muss den ganzen Satz über eingehalten werden.")),
 "set-21": dict(rule="6.2"),
 "side-switch": dict(rule="18.2.1"),
 "service-order": dict(rule="12.2"),
 "service-zone": dict(rule="12.4.3", expl=("The serve is made from the 8 m wide service zone behind the end line, where the server may move freely. At the hit or take-off he must not touch the court or the ground outside the zone; after the hit he may land inside the court.",
   "Der Aufschlag erfolgt aus der 8 m breiten Aufschlagzone hinter der Grundlinie, in der sich der Aufschläger frei bewegen darf. Beim Schlag oder Absprung darf er weder das Feld noch den Boden außerhalb der Zone berühren; nach dem Schlag darf er im Feld landen.")),
 "service-net": dict(rule="12.6.2", expl=("A serve that touches the net but still crosses the net plane completely through the crossing space is in play. It is a fault if it touches a teammate, goes out or fails to cross completely through the crossing space between the antennae.",
   "Ein Aufschlag, der das Netz berührt, die Netzebene aber trotzdem vollständig im Überquerungsraum überquert, bleibt im Spiel. Ein Fehler liegt vor, wenn er einen Mitspieler berührt, aus geht oder den Überquerungsraum zwischen den Antennen nicht vollständig durchquert.")),
 "three-hits": dict(rule="9.1", expl=("A team may touch the ball at most three times, and the block counts as the first of them. The first hit after the block may be played by any player, including the blocker, an exception to the no-two-in-a-row rule.",
   "Eine Mannschaft darf den Ball höchstens dreimal berühren, wobei der Block als erste Berührung zählt. Die erste Berührung nach dem Block darf jeder Spieler spielen, auch der Blockspieler; das ist eine Ausnahme von der Regel, nicht zweimal hintereinander zu berühren.")),
 "block-contact": dict(rule="14.4.1"),
 "finger-play": dict(rule="13.2.5", expl=("Overhand finger play is judged strictly. An overhand pass used as an attack hit must travel perpendicular to the line of the shoulders; the exception is a set to the partner. At the first hit with the fingers the ball may not touch the fingers consecutively, even within one action, except when defending a hard-driven ball.",
   "Das Spiel mit den Fingern wird streng beurteilt. Ein Zuspiel mit den Fingern, das als Angriffsschlag dient, muss senkrecht zur Schulterlinie fliegen; die Ausnahme ist ein Zuspiel zum Partner. Bei der ersten Berührung mit den Fingern darf der Ball die Finger nicht nacheinander berühren, auch nicht innerhalb einer Aktion, außer bei der Abwehr eines hart geschlagenen Balls.")),
 "no-open-hand-tip": dict(rule="13.2.3", expl=("An attack hit with an open-handed finger action, or with fingertips that are not rigid and together, is a fault. Hit with the knuckles (pokey), a fist, the heel of the hand or rigid, joined fingertips instead.",
   "Ein Angriffsschlag mit offener Fingeraktion oder mit Fingerspitzen, die nicht steif und geschlossen sind, ist ein Fehler. Stattdessen mit den Fingerknöcheln (Pokey), der Faust, dem Handballen oder steifen, geschlossenen Fingerspitzen schlagen.")),
 "catch-throw": dict(rule="9.3.3", expl=("The ball must be hit: it may rebound in any direction but must not be caught and/or thrown. A ball that visibly rests in the hands is a catch.",
   "Der Ball muss geschlagen werden: Er darf in jede Richtung abprallen, aber nicht gefangen und/oder geworfen werden. Ein Ball, der sichtbar in den Händen ruht, ist ein Fangfehler.")),
 "double-contact": dict(rule="9.3.4", expl=("Hitting the ball twice in a row with one player is a fault. Exceptions: consecutive contacts of the block in one action, the first hit after a block, and consecutive contacts at the first team hit unless it is played overhand with the fingers.",
   "Berührt ein Spieler den Ball zweimal hintereinander, ist das ein Fehler. Ausnahmen: aufeinanderfolgende Berührungen beim Block in einer Aktion, die erste Berührung nach einem Block und aufeinanderfolgende Kontakte bei der ersten Mannschaftsberührung, sofern sie nicht mit den Fingern von oben gespielt wird.")),
 "net-touch": dict(rule="11.3.1", expl=("Contact with the net between the antennae, or with an antenna, during the action of playing the ball is a fault. Touching the net outside the antennae is no fault unless it interferes with play. Reaching over to block is legal if you do not touch the ball or an opponent before or during the attack hit.",
   "Eine Berührung des Netzes zwischen den Antennen oder einer Antenne während der Aktion des Ballspielens ist ein Fehler. Das Netz außerhalb der Antennen zu berühren ist kein Fehler, solange es das Spiel nicht beeinflusst. Das Hinüberreichen beim Block ist erlaubt, wenn man vor oder während des Angriffsschlags weder den Ball noch einen Gegner berührt.")),
 "under-net": dict(rule="11.2.1", expl=("A player may enter the opponent's space, court or free zone, also under the net, if this does not interfere with the opponent's play.",
   "Ein Spieler darf den gegnerischen Raum, das gegnerische Feld oder die Freizone betreten, auch unter dem Netz, wenn es das Spiel des Gegners nicht stört.")),
 "time-out": dict(rule="15.4.1", expl=("Each team may take one 30-second time-out per set. In FIVB competitions an additional 30-second technical time-out is played in sets 1 and 2 when the sum of the points reaches 21; there is none in the deciding set.",
   "Jedes Team darf pro Satz eine Auszeit von 30 Sekunden nehmen. In FIVB-Wettbewerben gibt es in den Sätzen 1 und 2 zusätzlich eine technische Auszeit von 30 Sekunden, wenn die Punktesumme 21 erreicht; im Entscheidungssatz gibt es keine.")),
 "signals": dict(rule="4.1.4", expl=("Partners usually agree on hand signals made behind the back before the serve; the rules do not regulate them, but they must not interfere with play. Outside coaching during the match is not allowed in FIVB competitions.",
   "Die Partner vereinbaren üblicherweise Handzeichen hinter dem Rücken vor dem Aufschlag; die Regeln regeln sie nicht, sie dürfen aber das Spiel nicht stören. Coaching von außen ist in FIVB-Wettbewerben während des Spiels nicht erlaubt.")),
}
B_ADD = {
 "double-contact": [("extended-contact", ("Simultaneous Contact at the Net", "Gleichzeitige Berührung am Netz"),
   ("When two opponents touch the ball simultaneously over the net and it stays in play, the receiving team gets three new hits. Since 2025 play also continues when an extended contact is completed above the opponent's court.",
    "Berühren zwei Gegner den Ball gleichzeitig über dem Netz und bleibt er im Spiel, hat die annehmende Mannschaft wieder drei Berührungen. Seit 2025 geht das Spiel auch weiter, wenn eine verlängerte Berührung über dem gegnerischen Feld beendet wird."),
   "9.1.2")],
}
new = patch(src[:cut], I, I_ADD) + patch(src[cut:], B, B_ADD)
new = new.replace('("FIVB Beach Volleyball Rules 2025-2028", "FIVB Beachvolleyball-Regeln 2025-2028")', '("FIVB Official Beach Volleyball Rules 2025-2028", "FIVB Offizielle Beachvolleyball-Regeln 2025-2028")')
P.write_text(new + "\n")
