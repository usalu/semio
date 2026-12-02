"""🎯 One-shot emitter of `🗂️catalog/🎯️techniques/🔣️.json` (handcrafted data in compact form)."""
import json
from pathlib import Path

OUT = Path("/Users/ueli/Documents/semio/🎓️teaching/🏐️volleyball/🗂️catalog/🎯️techniques/🔣️.json")
FIVB, USAV, DVV = "fivb-coaches-manual", "usav-cap-manual", "dvv-trainerausbildung"
T = lambda en, de: {"en": en, "de": de}


def R(lo, hi, lit=False, *src):
    return {"min": lo, "max": hi, "basis": "literature" if lit else "authored-estimate", "sources": list(src) if lit else []}


TOP, BACK, SIDE, NONE = [0, 0, -1], [0, 0, 1], [0, 1, 0], [0, 0, 0]


def tech(id, title, summary, disc, family, contact, clip, cues, speed, angle, spin, height, timing):
    kind, rate, axis = spin
    return {
        "id": id, "title": T(*title), "summary": T(*summary), "discipline": disc, "family": family, "contact": contact, "clip": clip,
        "cues": [T(*c) for c in cues],
        "launch": {"speed": speed, "angle": angle, "spin": {"kind": kind, "rate": rate, "axis": axis}},
        "contactHeight": height,
        "timing": {"event": timing[0], "anchor": timing[1], "offsetMs": timing[2]},
    }


IB, I, B = ["indoor", "beach"], ["indoor"], ["beach"]
T_ = []
a = T_.append

a(tech("serve-underhand", ("Underhand Serve", "Aufschlag von unten"), ("The safest entry serve: the ball is released at hip height and struck with the fist or heel of the hand on a low, high-arcing path.", "Der sicherste Einstiegsaufschlag: Der Ball wird in Hüfthöhe losgelassen und mit Faust oder Handballen auf flacher Kurve mit hohem Bogen geschlagen."),
  IB, "serve", "one-hand", "float-serve",
  [("Stand with the opposite foot forward, ball held in the free hand in front of the hip.", "Mit dem Gegenfuß vorn stehen, den Ball in der freien Hand vor der Hüfte halten."), ("Swing the hitting arm back like a pendulum, eyes on the ball.", "Den Schlagarm wie ein Pendel nach hinten schwingen, Blick auf den Ball."), ("Release the ball and strike its centre with a firm fist or heel of the hand.", "Ball loslassen und die Ballmitte mit fester Faust oder Handballen treffen."), ("Follow through toward the target and step into the court.", "In Zielrichtung nachschwingen und ins Feld treten.")],
  R(9, 14), R(35, 55), ("none", R(0, 2), NONE), R(0.45, 0.6), ("contact", "toss-apex", R(100, 250))))

a(tech("serve-float", ("Float Serve", "Flatteraufschlag"), ("A standing overhand serve struck without spin so the ball wobbles unpredictably in flight, making reception hard.", "Ein Aufschlag aus dem Stand von oben ohne Drall, bei dem der Ball unberechenbar flattert und die Annahme erschwert."),
  IB, "serve", "one-hand", "float-serve",
  [("Toss low and stable, about 40 cm above the hitting shoulder, in front of the hitting arm.", "Den Ball niedrig und ruhig etwa 40 cm über die Schlagschulter werfen, vor den Schlagarm."), ("Draw the elbow back high, then step and rotate the hips into the shot.", "Den Ellbogen hoch nach hinten ziehen, dann Schritt und Hüftdrehung in den Schlag."), ("Strike the centre of the ball with a firm, flat hand, short and punchy.", "Die Ballmitte mit fester, flacher Hand kurz und knackig treffen."), ("Stop the hand at the ball: no wrist snap, no follow-through, so no spin.", "Die Hand am Ball stoppen: kein Handgelenkseinsatz, kein Nachschwingen, also kein Drall.")],
  R(14, 23, True, FIVB, USAV), R(3, 15), ("none", R(0, 2, True, FIVB), NONE), R(1.2, 1.4), ("contact", "toss-apex", R(0, 120))))

a(tech("serve-jump-float", ("Jump Float Serve", "Sprung-Flatteraufschlag"), ("A float serve struck in the air, higher and flatter than a standing float with a quicker, more aggressive trajectory.", "Ein Flatterball aus dem Sprung, höher und flacher geschlagen als aus dem Stand, mit schnellerer Flugbahn."),
  I, "serve", "one-hand", "jump-float-serve",
  [("Toss low and forward, a little over the head, so the approach can follow it.", "Den Ball niedrig und nach vorn werfen, knapp über Kopfhöhe, damit der Anlauf folgen kann."), ("Take two or three steps and jump forward off both feet.", "Zwei bis drei Schritte Anlauf und beidbeiniger Absprung nach vorn."), ("Hit the ball high at the jump apex with a stiff hand and no wrist snap.", "Den Ball am Sprungscheitel hoch mit steifer Hand und ohne Handgelenksschlag treffen."), ("Land inside the court, balanced, ready to defend.", "Im Feld ausbalanciert landen und abwehrbereit sein.")],
  R(17, 26, True, FIVB), R(-2, 10), ("none", R(0, 2, True, FIVB), NONE), R(1.55, 1.8), ("contact", "toss-apex", R(0, 100))))

a(tech("serve-topspin", ("Topspin Serve", "Topspin-Aufschlag"), ("A standing serve with forward rotation: the ball dips quickly after crossing the net and kicks forward on arrival.", "Ein Aufschlag aus dem Stand mit Vorwärtsdrall: Der Ball sinkt nach dem Netz schnell und springt beim Ankommen nach vorn."),
  IB, "serve", "one-hand", "topspin-serve",
  [("Toss slightly higher and in front of the hitting shoulder.", "Den Ball etwas höher und vor die Schlagschulter werfen."), ("Open the chest, pull the arm back and rotate through the hips.", "Brust öffnen, Arm zurückziehen und aus der Hüfte rotieren."), ("Hit the lower-middle of the ball and wrap the hand over the top.", "Die untere Ballmitte treffen und die Hand über den Ball abrollen."), ("Finish with a full wrist snap and arm swing toward the target.", "Mit vollem Handgelenkseinsatz und Armschwung zum Ziel abschließen.")],
  R(16, 23, True, FIVB), R(0, 15), ("topspin", R(25, 55), TOP), R(1.25, 1.5), ("contact", "toss-apex", R(0, 120))))

a(tech("serve-jump-topspin", ("Jump Topspin Serve", "Sprung-Topspin-Aufschlag"), ("The power serve of elite volleyball: a high toss, a full approach and a hard topspin hit that drives and dips steeply.", "Der Powerservice im Spitzenvolleyball: hoher Wurf, voller Anlauf und ein harter Topspin-Schlag mit steil abfallender Flugbahn."),
  I, "serve", "one-hand", "jump-serve",
  [("Toss high and forward with spin on the ball for a stable flight.", "Den Ball hoch und nach vorn mit leichtem Eigendrall für eine stabile Flugbahn werfen."), ("Approach in three to four steps timed to the toss, like a spike approach.", "In drei bis vier Schritten anlaufen, getaktet auf den Wurf, wie beim Angriffsanlauf."), ("Jump, draw the bow-and-arrow arm and hit the ball high in front of the shoulder.", "Abspringen, den Bogenspann-Arm aufziehen und den Ball hoch vor der Schulter treffen."), ("Snap the wrist over the ball to create strong topspin, land inside the court.", "Das Handgelenk über den Ball schnappen für kräftigen Topspin und im Feld landen.")],
  R(20, 33, True, FIVB, USAV), R(-8, 8), ("topspin", R(45, 95), TOP), R(1.65, 1.9), ("contact", "toss-apex", R(0, 100))))

a(tech("serve-sky-ball", ("Sky Ball Serve", "Himmelsaufschlag (Sky Ball)"), ("A beach serve sent very high so wind and sun make the ball hard to track; it falls almost vertically on the receiver.", "Ein Beach-Aufschlag, der sehr hoch gespielt wird, sodass Wind und Sonne die Annahme erschweren; er fällt fast senkrecht auf den Annehmer."),
  B, "serve", "one-hand", "sky-ball-serve",
  [("Toss slightly behind the head so the hit goes up, not forward.", "Den Ball leicht hinter den Kopf werfen, damit der Schlag nach oben statt nach vorn geht."), ("Hit the lower half of the ball with the heel of the hand, steep and firm.", "Die untere Ballhälfte mit dem Handballen steil und fest treffen."), ("Aim for the deep third of the court, using the wind to help the drop.", "Auf das tiefe Feldelement zielen und den Wind zum Absacken nutzen."), ("Use it into the sun or with a headwind, not with a strong tailwind.", "Mit Sonne im Gesicht des Gegners oder Gegenwind einsetzen, nicht bei starkem Rückenwind.")],
  R(14, 18), R(58, 72), ("none", R(0, 6), NONE), R(1.1, 1.35), ("contact", "toss-apex", R(0, 150))))

a(tech("pass-forearm", ("Forearm Pass (Reception)", "Unteres Zuspiel (Annahme, Baggern)"), ("The core reception technique: the ball is played with the joined forearms, steered by the platform angle to the target.", "Die Kerntechnik der Annahme: Der Ball wird mit den verbundenen Unterarmen gespielt und über den Plattformwinkel zum Ziel gesteuert."),
  IB, "pass", "forearms", "forearm-pass",
  [("Read the server, then move into a low, balanced stance behind the ball's line.", "Aufschläger lesen, dann tief und ausbalanciert hinter die Ballflugbahn gehen."), ("Join the forearms into one flat platform, arms straight, shoulders over knees.", "Die Unterarme zu einer flachen Plattform verbinden, Arme gestreckt, Schultern über den Knien."), ("Angle the platform to the target and let the legs extend through the ball.", "Die Plattform zum Ziel ausrichten und die Beine durch den Ball strecken."), ("Do not swing the arms; absorb speed on hard serves.", "Die Arme nicht schwingen; bei harten Aufschlägen die Geschwindigkeit absorbieren.")],
  R(6, 9), R(55, 75), ("backspin", R(0, 15), BACK), R(0.25, 0.55), ("platform-ready", "ball-arrival", R(-400, -150))))

a(tech("pass-overhand", ("Overhand Pass", "Oberes Zuspiel als Annahme (Pritschen)"), ("Receiving a soft or float serve with the fingers above the forehead: precise, but legally demanding because of the double-contact rule.", "Die Annahme eines weichen Aufschlags mit den Fingern über der Stirn: präzise, aber wegen der Doppelberührung regeltechnisch anspruchsvoll."),
  IB, "pass", "hands", "overhand-pass",
  [("Get under the ball early and square the shoulders to the target.", "Früh unter den Ball kommen und die Schultern zum Ziel ausrichten."), ("Form a window with the hands above the forehead, elbows out.", "Mit den Händen ein Fenster über der Stirn bilden, Ellbogen nach außen."), ("Contact with the pads of all ten fingers at the same time, no spin, no hold.", "Mit den Fingerkuppen aller zehn Finger gleichzeitig spielen, ohne Drall und ohne Halten."), ("Extend legs and arms to the target; on the beach keep the shoulder line clean.", "Beine und Arme zum Ziel strecken; im Beach die Schulterlinie sauber halten.")],
  R(6, 10), R(50, 75), ("backspin", R(2, 10), BACK), R(1.0, 1.2), ("platform-ready", "ball-arrival", R(-300, -100))))

a(tech("set-hand-front", ("Front Set", "Pritschen nach vorn (Zuspiel)"), ("The overhead set forward toward the setter's front-row target, the building block of every attack.", "Das obere Zuspiel nach vorn zum Ziel am Netz, der Grundbaustein jedes Angriffs."),
  IB, "set", "hands", "overhand-set",
  [("Arrive early, feet shoulder-width, hips and shoulders square to the target.", "Früh ankommen, Füße schulterbreit, Hüfte und Schultern zum Ziel ausgerichtet."), ("Hands form a triangle above the forehead, fingers spread and soft.", "Die Hände bilden ein Dreieck über der Stirn, Finger gespreizt und weich."), ("Extend legs, then arms and wrists together, ball leaves the fingertips cleanly.", "Beine strecken, dann Arme und Handgelenke gemeinsam, der Ball verlässt die Fingerkuppen sauber."), ("Follow the ball with the hands and keep the same body line for every set.", "Den Ball mit den Händen begleiten und für jeden Pass dieselbe Körperlinie halten, damit der Block nichts liest.")],
  R(8, 12), R(50, 70), ("backspin", R(5, 15), BACK), R(1.05, 1.25), ("platform-ready", "ball-arrival", R(-350, -120))))

a(tech("set-hand-back", ("Back Set", "Rückwärts-Zuspiel"), ("The overhead set over the head toward the right-side attacker, disguised so the blockers cannot read the direction.", "Das obere Zuspiel über den Kopf zum Angreifer auf Rechtsaußen, so verdeckt, dass der Block die Richtung nicht lesen kann."),
  IB, "set", "hands", "back-set",
  [("Take the same stance and hand shape as for a front set to hide the intention.", "Dieselbe Haltung und Handform wie beim Vorwärtszuspiel einnehmen, um die Absicht zu verbergen."), ("Place the ball slightly behind the forehead and lift the chest.", "Den Ball leicht hinter der Stirn aufnehmen und die Brust öffnen."), ("Extend through the back, arching the spine, arms push up and back.", "Durch den Rücken strecken, Wirbelsäule überstrecken, Arme nach oben und hinten drücken."), ("Aim for the same height and distance from the net as the front set.", "Dieselbe Höhe und denselben Netzabstand wie beim Vorwärtszuspiel anpeilen.")],
  R(8, 12), R(50, 68), ("backspin", R(5, 15), BACK), R(1.05, 1.25), ("platform-ready", "ball-arrival", R(-350, -120))))

a(tech("set-hand-quick", ("Quick Set (First Tempo)", "Schnelles Zuspiel (Erstes Tempo)"), ("A low, fast set to the middle blocker, released as the attacker approaches so the hit comes before the block can close.", "Ein flaches, schnelles Zuspiel zum Mittelblocker, das schon während des Anlaufs gespielt wird, damit der Schlag vor dem Block kommt."),
  I, "set", "hands", "overhand-set",
  [("Stay close to the net and set from a square, quiet body position.", "Nah am Netz bleiben und aus einer ruhigen, ausgerichteten Körperposition spielen."), ("Release the ball when the middle starts the last step, not when he jumps.", "Den Ball loslassen, wenn der Mittelblocker den letzten Schritt beginnt, nicht erst beim Absprung."), ("Keep the set low, about one metre above the tape, and close to the net.", "Das Zuspiel flach, etwa einen Meter über der Netzkante, und nah am Netz halten."), ("Communicate the tempo before the rally.", "Das Tempo schon vor dem Ballwechsel kommunizieren.")],
  R(6, 8.5), R(30, 50), ("backspin", R(5, 15), BACK), R(1.05, 1.25), ("contact", "attacker-takeoff", R(-150, 50))))

a(tech("set-hand-high-outside", ("High Outside Set", "Hohes Außenzuspiel"), ("A high set to the left antenna, the safe option to rescue a bad pass or to run a high-ball offence.", "Ein hohes Zuspiel zur linken Antenne, die sichere Option nach schlechter Annahme oder für ein Hochball-Spiel."),
  IB, "set", "hands", "overhand-set",
  [("Turn the shoulders to the outside hitter, hands high above the forehead.", "Die Schultern zum Außenangreifer drehen, Hände hoch über der Stirn."), ("Push up and out with the legs and arms to give the ball height.", "Mit Beinen und Armen nach oben und außen drücken, um dem Ball Höhe zu geben."), ("Make the apex five to six metres high, 0.5 m inside the antenna.", "Den Scheitelpunkt in fünf bis sechs Metern Höhe, 0,5 m innerhalb der Antenne ansetzen."), ("Place the ball so the hitter can approach and swing at full speed.", "Den Ball so platzieren, dass der Angreifer mit vollem Tempo anlaufen und schlagen kann.")],
  R(9, 13), R(55, 72), ("backspin", R(5, 15), BACK), R(1.05, 1.25), ("platform-ready", "ball-arrival", R(-350, -120))))

a(tech("set-bump", ("Bump Set", "Baggern als Zuspiel"), ("A forearm set when the ball is too low, too hard or too fast for hands; accurate placement needs a very stable platform.", "Ein Zuspiel mit den Unterarmen, wenn der Ball zu tief, zu hart oder zu schnell für die Hände ist; für genaue Platzierung ist eine sehr stabile Plattform nötig."),
  IB, "set", "forearms", "bump-set",
  [("Get behind the ball and aim the platform toward the target.", "Hinter den Ball kommen und die Plattform zum Ziel ausrichten."), ("Keep the platform flat and let the legs lift the ball.", "Die Plattform flach halten und den Ball mit den Beinen anheben."), ("Contact on the flat part of the forearms, not on the wrist.", "Den Ball auf der flachen Unterarmpartie treffen, nicht auf dem Handgelenk."), ("Aim for a high, soft ball the hitter can attack.", "Einen hohen, weichen Ball spielen, den der Angreifer verwerten kann.")],
  R(7, 11), R(50, 70), ("backspin", R(0, 8), BACK), R(0.3, 0.7), ("platform-ready", "ball-arrival", R(-300, -100))))

a(tech("attack-spike-line", ("Spike Down the Line", "Schmetterschlag Longline"), ("A full-power hit that follows the sideline: the shortest path to the floor, hard to defend if the block does not seal the line.", "Ein kraftvoller Schlag entlang der Seitenlinie: kürzester Weg zum Boden, schwer zu verteidigen, wenn der Block die Linie nicht schließt."),
  IB, "attack", "hands", "approach-spike",
  [("Approach in three or four steps, last two steps long and fast.", "In drei bis vier Schritten anlaufen, die letzten beiden Schritte lang und schnell."), ("Jump off both feet, swing the arms up, draw the hitting arm back with a high elbow.", "Beidbeinig abspringen, die Arme nach oben schwingen und den Schlagarm mit hohem Ellbogen aufziehen."), ("Contact at full reach in front of the hitting shoulder, hand wraps over the ball.", "Den Ball bei vollem Reichweitenpunkt vor der Schlagschulter treffen, die Hand über den Ball abrollen."), ("Square the shoulder to the line and hit through the ball.", "Die Schulter zur Linie ausrichten und durch den Ball schlagen.")],
  R(15, 33, True, FIVB, USAV), R(-30, -5), ("topspin", R(30, 70), TOP), R(1.55, 1.85), ("contact", "set-apex", R(-60, 140))))

a(tech("attack-spike-cross", ("Spike Cross-Court", "Schmetterschlag Cross"), ("A hit across the body toward the diagonal: the longest hitting path and the broadest margin of error.", "Ein Schlag quer über den Körper in die Diagonale: längster Flugweg und größter Fehlerspielraum."),
  IB, "attack", "hands", "approach-spike",
  [("Use the same approach and jump as for the line hit to hide the direction.", "Denselben Anlauf und Absprung wie bei Longline nutzen, um die Richtung zu verbergen."), ("Turn the hips and shoulders toward the cross-court target.", "Hüfte und Schultern zum Cross-Ziel drehen."), ("Contact slightly outside the ball with a sharp wrist snap for topspin and a lateral component.", "Den Ball leicht außen mit scharfem Handgelenk für Topspin und seitliche Komponente treffen."), ("Aim at the court's deep corner or the seam between two defenders.", "In die tiefe Ecke oder die Lücke zwischen zwei Abwehrspielern zielen.")],
  R(15, 33, True, FIVB, USAV), R(-25, -3), ("topspin", R(30, 70), [0, 0.3, -0.954]), R(1.55, 1.85), ("contact", "set-apex", R(-60, 140))))

a(tech("attack-tip", ("Tip", "Finte (Lob mit den Fingern)"), ("A soft placed attack with the fingertips over or around the block to an empty zone; a rhythm breaker.", "Ein weicher, platzierter Angriff mit den Fingerspitzen über oder neben den Block in eine freie Zone; ein Rhythmusbrecher."),
  I, "attack", "one-hand", "tip",
  [("Start the approach and arm swing as for a hard hit.", "Anlauf und Armschwung wie bei einem harten Schlag beginnen."), ("At the last moment slow the hand and hit the ball with straight fingers.", "Im letzten Moment die Hand verlangsamen und den Ball mit gestreckten Fingern spielen."), ("Aim at the zone where defenders are not, usually behind the block or short.", "In die Zone spielen, wo keine Abwehrspieler stehen, meist hinter den Block oder kurz."), ("Keep the contact clean: an open-hand scoop is a fault.", "Den Kontakt sauber halten: Ein Schaufeln mit offener Hand ist ein Fehler.")],
  R(4, 11), R(-20, 20), ("none", R(0, 10), NONE), R(1.55, 1.85), ("contact", "set-apex", R(0, 150))))

a(tech("attack-roll-shot", ("Roll Shot", "Roll-Shot (Rollball)"), ("A medium-speed hit with strong topspin, delivered from a full swing so the ball clears the block and drops quickly.", "Ein mitteltempo Schlag mit starkem Topspin aus vollem Schwung, sodass der Ball über den Block fliegt und schnell abfällt."),
  IB, "attack", "hands", "roll-shot",
  [("Use a full approach and arm swing so the defenders expect a hard hit.", "Vollen Anlauf und Armschwung zeigen, damit die Abwehr einen harten Schlag erwartet."), ("Slow the hand at contact and roll it over the top of the ball.", "Beim Kontakt die Hand verlangsamen und über den Ball abrollen."), ("Aim for the deep court or the corner behind the middle defender.", "In das tiefe Feld oder die Ecke hinter dem Mittelabwehrspieler zielen."), ("Hold the roll for balls that are set too deep or too tight to the net.", "Den Roll-Shot bei zu tiefen oder zu engen Zuspielen einsetzen.")],
  R(9, 17), R(-5, 25), ("topspin", R(30, 70), TOP), R(1.55, 1.85), ("contact", "set-apex", R(0, 150))))

a(tech("attack-cut-shot", ("Cut Shot", "Cut-Shot (Schnittball)"), ("A sharp angled hit from the line toward the opposite sideline, curving away from the block, a staple beach shot.", "Ein scharfer Winkelschlag von der Linie zur gegenüberliegenden Seitenlinie, der am Block vorbeidreht, ein Standard-Beach-Schlag."),
  B, "attack", "hands", "cut-shot",
  [("Approach square to the net and keep the hitting arm high.", "Parallel zum Netz anlaufen und den Schlagarm hoch halten."), ("Turn the shoulders and hand toward the short diagonal.", "Schultern und Hand in die kurze Diagonale drehen."), ("Brush the outside of the ball with the hand to create sidespin.", "Die Außenseite des Balls mit der Hand streifen, um Seitendrall zu erzeugen."), ("Aim for the sideline close to the net behind the block.", "Auf die Seitenlinie nah am Netz hinter dem Block zielen.")],
  R(12, 24), R(-30, -5), ("sidespin", R(20, 50), SIDE), R(1.5, 1.8), ("contact", "set-apex", R(0, 150))))

a(tech("attack-pokey", ("Pokey (Knuckle Shot)", "Pokey (Knöchelschlag)"), ("A soft shot played with the stiff knuckles or the back of the fingers: legal on the beach where open-hand tips are not.", "Ein weicher Schlag mit den steifen Fingerknöcheln oder dem Handrücken der Finger: erlaubt im Beach, wo Fingerspitzen-Finten nicht zulässig sind."),
  IB, "attack", "one-hand", "tip",
  [("Show the full hit and fold the fingers into a firm knuckle surface.", "Den vollen Schlag zeigen und die Finger zu einer festen Knöchelfläche einklappen."), ("Contact the ball with the stiff knuckles, no wrist flick.", "Den Ball mit den steifen Fingerknöcheln treffen, kein Handgelenksschnipsen."), ("The ball floats slightly without spin, making it hard to dig.", "Der Ball flattert leicht ohne Drall, was die Abwehr erschwert."), ("Place it deep into the open corner.", "In die freie tiefe Ecke platzieren.")],
  R(5, 11), R(-10, 25), ("none", R(0, 5), NONE), R(1.5, 1.8), ("contact", "set-apex", R(0, 150))))

for pre, d, title_en, title_de, clip_speed in (("single", IB, "Single Block", "Einerblock", R(6, 22)), ("double", I, "Double Block", "Doppelblock", R(6, 22))):
    for mode, (men, mde) in (("read", ("Read", "Lesen")), ("swing", ("Swing", "Schwung"))):
        if mode == "read":
            tim = ("take-off", "attacker-takeoff", R(0, 100))
            sm_en = "Waits for the set and the attacker's approach and jumps with them: more flexible, a little later."
            sm_de = "Wartet auf Zuspiel und Anlauf des Angreifers und springt mit ihm: flexibler, etwas später."
            cue_en = "Read the setter, then the hitter's approach; jump once the hitter leaves the ground."
            cue_de = "Den Zuspieler und dann den Anlauf des Angreifers lesen; springen, sobald der Angreifer abhebt."
        else:
            tim = ("take-off", "set-release", R(0, 150))
            sm_en = "Commits to a position and jumps on the set release: earlier and stronger, but less adaptable."
            sm_de = "Legt sich auf eine Position fest und springt beim Zuspiel: früher und kräftiger, aber weniger anpassungsfähig."
            cue_en = "Jump as the set leaves the setter's hands and swing the arms over the net."
            cue_de = "Springen, wenn der Ball die Hände des Zuspielers verlässt, und die Arme über das Netz schwingen."
        shared = [
            ("Close the gap, shoulder-width hands, thumbs toward the net.", "Die Lücke schließen, Hände schulterbreit, Daumen zum Netz."),
            (cue_en, cue_de),
            ("Press the hands over the net, fingers spread and wrists firm, shoulders in the net's plane.", "Die Hände über das Netz drücken, Finger gespreizt, Handgelenke fest, Schultern in Netzebene."),
            ("Land balanced, turn and transition to attack cover or dig.", "Ausbalanciert landen, drehen und in Angriffsabsicherung oder Abwehr wechseln."),
        ]
        if pre == "double":
            shared.insert(1, ("Close the seam to the second blocker: hands, shoulders and hips together.", "Die Lücke zum zweiten Blockspieler schließen: Hände, Schultern und Hüfte zusammen."))
        a(tech(f"block-{pre}-{mode}", (f"{title_en} ({men})", f"{title_de} ({mde})"), (sm_en, sm_de), d, "block", "block", "block-jump", shared,
               clip_speed, R(-75, -30), ("none", R(0, 20), NONE), R(1.6, 1.95), tim))

a(tech("dig", ("Dig", "Feldabwehr (Dig)"), ("Defending a hard-hit ball from a low stance with the platform, absorbing the speed and lifting a high ball to the setter.", "Die Abwehr eines hart geschlagenen Balls aus tiefer Haltung mit der Plattform: Geschwindigkeit aufnehmen und einen hohen Ball zum Zuspieler spielen."),
  IB, "defense", "forearms", "dig",
  [("Start in a low ready stance with weight on the balls of the feet and eyes on the hitter.", "Mit tiefem Grundstand, Gewicht auf den Fußballen und Blick auf den Angreifer beginnen."), ("Move early with a shuffle step and stop the feet before the ball arrives.", "Früh mit Nachstellschritten bewegen und die Füße stoppen, bevor der Ball ankommt."), ("Drop the platform below the ball, angle it toward the target and give with the arms.", "Die Plattform unter den Ball bringen, zum Ziel ausrichten und mit den Armen nachgeben."), ("Aim high and to the middle of the court so the setter has time.", "Hoch und in die Feldmitte spielen, damit der Zuspieler Zeit hat.")],
  R(5, 12), R(55, 80), ("backspin", R(0, 10), BACK), R(0.1, 0.45), ("platform-ready", "ball-arrival", R(-250, -80))))

a(tech("dig-sprawl", ("Sprawl / Dive", "Hechtbagger (Sprawl)"), ("A low reach to save a ball beyond the normal stance, finishing with a slide or roll that cushions the fall.", "Ein tiefer Ausfallschritt zur Rettung eines Balls außerhalb der normalen Reichweite, abgefedert durch Rutschen oder Abrollen."),
  IB, "defense", "one-hand", "sprawl",
  [("Take a long step, drop the hips and extend one arm under the ball.", "Einen langen Schritt machen, die Hüfte absenken und einen Arm unter den Ball strecken."), ("Contact the ball with the back of the hand or forearm and lift it.", "Den Ball mit Handrücken oder Unterarm treffen und anheben."), ("Slide on the chest and thighs, chin up, hands out of the way.", "Auf Brust und Oberschenkeln rutschen, Kinn oben und Hände aus dem Weg."), ("Get up quickly and cover the next play.", "Rasch aufstehen und das nächste Spiel absichern.")],
  R(4, 9), R(45, 75), ("none", R(0, 5), NONE), R(0.0, 0.2), ("platform-ready", "ball-arrival", R(-250, -60))))

a(tech("dig-pancake", ("Pancake", "Pancake (Handrückenabwehr)"), ("The hand is slid flat on the floor under a falling ball, which bounces off the back of the hand; a last-resort save.", "Die Hand wird flach über den Boden unter den fallenden Ball geschoben, der vom Handrücken abprallt; eine Notrettung."),
  IB, "defense", "one-hand", "sprawl",
  [("Dive forward and stretch the arm with the palm down and the fingers spread.", "Nach vorn hechten und den Arm mit der Handfläche nach unten und gespreizten Fingern strecken."), ("Slide the hand flat along the floor before the ball lands.", "Die Hand flach über den Boden schieben, bevor der Ball aufkommt."), ("Let the ball hit the back of the hand and bounce up.", "Den Ball auf den Handrücken fallen und nach oben abprallen lassen."), ("Get up and be ready for the next ball.", "Aufstehen und für den nächsten Ball bereit sein.")],
  R(3, 7), R(40, 70), ("none", R(0, 3), NONE), R(0.0, 0.08), ("platform-ready", "ball-arrival", R(-200, -60))))

doc = {
    "schema": "semio.volleyball.technique/v1",
    "sources": [
        {"id": FIVB, "title": T("FIVB Volleyball Coaches Manual, Level I (2012) and Level II (2016)", "FIVB Volleyball Coaches Manual, Stufe I (2012) und Stufe II (2016)"), "publisher": "FIVB", "year": 2012},
        {"id": USAV, "title": T("USA Volleyball Coaching Accreditation Program (CAP) Manual (program discontinued, edition year unverified)", "USA-Volleyball Trainerakkreditierung (CAP), Handbuch (Programm eingestellt, Ausgabejahr nicht verifiziert)"), "publisher": "USA Volleyball", "year": 2019},
        {"id": DVV, "title": T("Czimek (ed.) and DVV: Volleyball Training & Coaching. Combined framework training concept for volleyball and beach volleyball", "Czimek (Hrsg.) und DVV: Volleyball. Training & Coaching. Kombinierte Rahmentrainingskonzeption Volleyball und Beach-Volleyball des Deutschen Volleyball-Verbandes"), "publisher": "Meyer & Meyer, Deutscher Volleyball-Verband", "year": 2017},
    ],
    "techniques": T_,
}
OUT.write_text(json.dumps(doc, ensure_ascii=False, indent=2) + "\n")
print(len(T_))
