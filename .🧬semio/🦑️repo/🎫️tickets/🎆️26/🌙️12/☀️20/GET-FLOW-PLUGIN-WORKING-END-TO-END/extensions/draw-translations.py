import re, json
src = open('🦀️.rs').read()
channels = {}
def c(name, en, de): channels[name] = {"en": en, "de": de}
for line in """x|X|X
y|Y|Y
width|Width|Breite
height|Height|Höhe
cx|Center X|Mitte X
cy|Center Y|Mitte Y
rx|Radius X|Radius X
ry|Radius Y|Radius Y
r|Radius|Radius
x1|Start X|Start X
y1|Start Y|Start Y
x2|End X|Ende X
y2|End Y|Ende Y
c1x|Control 1 X|Kontrollpunkt 1 X
c1y|Control 1 Y|Kontrollpunkt 1 Y
c2x|Control 2 X|Kontrollpunkt 2 X
c2y|Control 2 Y|Kontrollpunkt 2 Y
points|Points|Punkte
data|Path data|Pfaddaten
closed|Closed|Geschlossen
drawing|Drawing|Zeichnung
draw.drawing|Drawing|Zeichnung
drawings|Drawings|Zeichnungen
a|First drawing|Erste Zeichnung
b|Second drawing|Zweite Zeichnung
target|Target|Ziel
clip|Clip shape|Schnittform
distance|Distance|Abstand
tolerance|Tolerance|Toleranz
t|Fraction|Anteil
count|Count|Anzahl
start|Start angle|Startwinkel
sweep|Sweep angle|Öffnungswinkel
outer|Outer radius|Außenradius
inner|Inner radius|Innenradius
radius|Corner radius|Eckenradius
sides|Sides|Seiten
columns|Columns|Spalten
rows|Rows|Zeilen
head|Head length|Spitzenlänge
offset|Line distance|Linienabstand
size|Text size|Schriftgröße
text|Text|Text
label|Label|Beschriftung
decimals|Decimals|Nachkommastellen
family|Font|Schriftart
align|Alignment|Ausrichtung
angle|Angle (radians)|Winkel (Radiant)
color|Color|Farbe
colorR|Red|Rot
colorG|Green|Grün
colorB|Blue|Blau
colorA|Alpha|Alpha
startColor|Start color|Startfarbe
endColor|End color|Endfarbe
startR|Start red|Startfarbe Rot
startG|Start green|Startfarbe Grün
startB|Start blue|Startfarbe Blau
startA|Start alpha|Startfarbe Alpha
endR|End red|Endfarbe Rot
endG|End green|Endfarbe Grün
endB|End blue|Endfarbe Blau
endA|End alpha|Endfarbe Alpha
cap|Line cap|Linienende
join|Line join|Linienverbindung
dash|Dash pattern|Strichmuster
opacity|Opacity|Deckkraft
dx|Shift X|Verschiebung X
dy|Shift Y|Verschiebung Y
sx|Scale X|Skalierung X
sy|Scale Y|Skalierung Y
ax|Skew X|Scherung X
ay|Skew Y|Scherung Y
xx|Matrix XX|Matrix XX
yx|Matrix YX|Matrix YX
xy|Matrix XY|Matrix XY
yy|Matrix YY|Matrix YY
horizontal|Horizontal|Waagerecht
vertical|Vertical|Senkrecht
axis|Axis|Achse
proportional|Keep proportions|Proportionen halten
turn|Turn copies|Kopien mitdrehen
layers|Layer numbers|Ebenennummern
name|Group name|Gruppenname
point|Point|Punkt
tangent|Tangent|Tangente
direction|Tangent angle|Tangentenwinkel
length|Length|Länge
points_out|Points|Punkte
tangents|Tangents|Tangenten
spacing|Spacing|Abstand
center|Center|Mitte
area|Area|Fläche
perimeter|Perimeter|Umfang
inside|Inside|Innerhalb
shapes|Shapes|Formen
contours|Contours|Konturen
svg|SVG text|SVG-Text
pdf|PDF (base64)|PDF (Base64)
lines|Lines|Zeilen""".split('\n'):
    c(*line.split('|'))
german = """shape.rect|Rechteck|Achsparalleles Rechteck
shape.ellipse|Ellipse|Ellipse um einen Mittelpunkt
shape.circle|Kreis|Kreis um einen Mittelpunkt
shape.line|Linie|Linie zwischen zwei Punkten
shape.polygon|Polygon|Geschlossenes Vieleck durch Punkte
shape.star|Stern|Stern mit wählbarer Zackenzahl
shape.roundedRect|Abgerundetes Rechteck|Rechteck mit runden Ecken
shape.sector|Kreissektor|Tortenstück eines Kreises
shape.ring|Kreisring|Ring zwischen zwei Kreisen
shape.regularPolygon|Regelmäßiges Vieleck|Vieleck mit gleichen Seiten
shape.grid|Raster|Linien, die ein Feld in Spalten und Zeilen teilen
shape.arrow|Pfeil|Pfeil vom Anfang zur Spitze
shape.dimension|Bemaßung|Maßlinie mit Pfeilen und gemessenem Wert
path.polyline|Linienzug|Offener Pfad durch Punkte
path.rect|Rechteckpfad|Rechteck als Pfad
path.arc|Bogen|Kreisbogen ab einem Startwinkel
path.quadratic|Quadratische Kurve|Kurve mit einem Kontrollpunkt
path.cubic|Kubische Kurve|Kurve mit zwei Kontrollpunkten
path.spline|Spline|Glatte Kurve durch alle Punkte
path.svg|SVG-Pfad|Pfad aus SVG-Pfaddaten
path.close|Pfad schließen|Schließt jede offene Kontur
path.reverse|Pfad umkehren|Kehrt die Richtung eines Pfads um
path.offset|Pfad versetzen|Parallele Kontur; positiv vergrößert geschlossene Formen
path.simplify|Pfad vereinfachen|Entfernt Punkte, die die Kontur kaum ändern
path.at|Punkt auf Pfad|Punkt, Tangente und Länge an einem Anteil des Pfads
path.divide|Pfad teilen|Punkte, die einen Pfad in gleiche Teile teilen
style.fill|Füllung|Einfarbige Füllung
style.stroke|Kontur|Umriss mit Breite, Strichmuster, Ende und Verbindung
style.opacity|Deckkraft|Macht eine Zeichnung durchscheinend
gradient.linear|Linearer Verlauf|Füllung mit Verlauf entlang einer Linie
gradient.radial|Radialer Verlauf|Füllung mit Verlauf von der Mitte nach außen
xform.translate|Verschieben|Verschiebt eine Zeichnung
xform.rotate|Drehen|Dreht eine Zeichnung um den Ursprung
xform.scale|Skalieren|Skaliert eine Zeichnung vom Ursprung aus
xform.skew|Scheren|Neigt eine Zeichnung um zwei Winkel
xform.mirror|Spiegeln|Spiegelt an einer Geraden durch einen Punkt
xform.matrix|Matrix|Wendet eine affine Matrix an
xform.fit|In Feld einpassen|Verschiebt und skaliert eine Zeichnung in ein Feld
arrange.align|Ausrichten|Richtet Zeichnungen an ihrem gemeinsamen Rahmen aus
arrange.distribute|Verteilen|Setzt Zeichnungen mit gleichen Zwischenräumen
array.linear|Lineare Anordnung|Kopien in einer Reihe mit festem Schritt
array.polar|Polare Anordnung|Kopien um einen Mittelpunkt
array.grid|Rasteranordnung|Kopien in Spalten und Zeilen
group.merge|Zusammenfassen|Fasst Zeichnungen zu einer Gruppe zusammen
group.named|Benannte Gruppe|Gruppiert Zeichnungen unter einem Namen
group.layers|Ebenenreihenfolge|Zeichnet in der Reihenfolge der Ebenennummern
bool.union|Vereinigung|Fläche, die eine der Zeichnungen bedeckt
bool.difference|Differenz|Erste Zeichnung ohne die zweite
bool.intersection|Schnittmenge|Fläche, die beide Zeichnungen bedecken
bool.xor|Exklusives Oder|Fläche, die genau eine Zeichnung bedeckt
clip.apply|Beschneiden|Zeigt nur, was in der Schnittform liegt
text|Text|Textbeschriftung, auch mehrzeilig
text.size|Textgröße|Gemessene Breite und Höhe eines Textes
inspect.bounds|Begrenzungsrahmen|Kleinster Rahmen um eine Zeichnung
inspect.area|Flächeninhalt|Von den Formen umschlossene Fläche
inspect.perimeter|Umfang|Länge aller Konturen
inspect.contains|Enthält Punkt|Ob ein Punkt in einer Zeichnung liegt
inspect.points|Pfadpunkte|Eck- und Endpunkte der Konturen
inspect.count|Formenanzahl|Anzahl der Formen und Konturen
inspect.name|Gruppenname|Name einer benannten Gruppe
export.svg|SVG exportieren|Zeichnung als SVG-Text
export.pdf|PDF exportieren|Zeichnung als PDF-Datei in Base64"""
de = {("draw." + a): (b, s) for a, b, s in (l.split('|') for l in german.split('\n'))}
out = {}
table = src[src.index('fn table()'):src.index('/// 📦️ Registers all draw operators.')]
for line in table.split('\n'):
    m = re.match(r'\s*row\(\w+, \["([^"]+)", "([^"]+)", "[^"]+", "[^"]+", "[^"]+", "([^"]+)"\], (.*)\),$', line)
    if not m: continue
    op, name, summary, rest = m.groups()
    names = []
    for kind, arg in re.findall(r'\b(number|word|flag|drawing|color_value|items|result|list_result|typed|corners|made|rgba)\((?:"([^"]*)")?', rest):
        if kind == 'corners': names.append('points')
        elif kind == 'made': names.append('draw.drawing')
        elif kind == 'rgba': names += [arg + p for p in 'RGBA']
        else: names.append(arg)
    entry = {"name": {"en": name, "de": de[op][0]}, "summary": {"en": summary, "de": de[op][1]}, "channels": {}}
    for n in dict.fromkeys(names):
        entry["channels"][n] = channels[n]
    if op == "draw.shape.dimension":
        entry["channels"]["offset"] = channels["offset"]
    if op == "draw.style.stroke":
        entry["channels"]["width"] = {"en": "Stroke width", "de": "Strichbreite"}
    out[op] = entry
groups = {"Shapes": "Formen", "Paths": "Pfade", "Style": "Stil", "Transform": "Transformieren", "Arrange": "Anordnen", "Array": "Vervielfältigen", "Group": "Gruppen", "Boolean": "Boolesch", "Clip": "Beschneiden", "Text": "Text", "Inspect": "Untersuchen", "Export": "Export", "Gradient": "Verlauf"}
words = {"butt": ("Butt", "Stumpf"), "round": ("Round", "Rund"), "square": ("Square", "Quadratisch"), "miter": ("Miter", "Gehrung"), "bevel": ("Bevel", "Abgeschrägt"), "none": ("Unchanged", "Unverändert"), "left": ("Left", "Links"), "center": ("Center", "Mitte"), "right": ("Right", "Rechts"), "top": ("Top", "Oben"), "middle": ("Middle", "Mitte"), "bottom": ("Bottom", "Unten"), "x": ("Horizontal", "Horizontal"), "y": ("Vertical", "Vertikal"), **{family: (family, family) for family in ["Anta", "Kelly Slab", "Share Tech Mono", "Noto Emoji"]}}
for m in re.finditer(r'row\(\w+, \["([^"]+)", "[^"]+", "[^"]+", "[^"]+", "([^"]+)"', table):
    out[m.group(1)]["group"] = {"en": m.group(2), "de": groups[m.group(2)]}
families = re.search(r'const FAMILIES: \[&str; 4\] = \[([^\]]*)\]', src).group(1)
declared = src[src.index('const CHOICES'):src.index('/// 🎛️ One choice control')]
for op, channel, choices in re.findall(r'\("([^"]+)", "([^"]+)", &(?:\[([^\]]*)\]|FAMILIES)\)', declared):
    for choice in re.findall(r'"([^"]+)"', families if choices == "" else choices):
        en, german_word = words[choice]
        out[op].setdefault("choices", {})[choice] = {"en": en, "de": german_word}
assert len(out) == len(de), (len(out), len(de), set(de) - set(out))
open('🌐️translations/🔣️.json', 'w').write(json.dumps(out, ensure_ascii=False, indent=2) + "\n")
print(len(out))
