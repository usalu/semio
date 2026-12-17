exec(open(__file__.replace('remaining_notes.py','remaining.py')).read().split("for n in sys.argv")[0])
for n,changes in {
'used-microwave-oven':[('; knobs, plug', '. Both rotary controls project 30 mm. The plug'),('; Knöpfe, Stecker','. Beide Drehknöpfe stehen 30 mm vor. Stecker')],
'tilt-window':[('3D only, a massing of the 1:200 parts: plain sash sections, 30 mm hinge knuckles and stay bars;', 'The simplified sash has plain sections, 30 mm hinge knuckles and 50 mm stays.'),(' the stops belong',' The stops belong'),('Nur 3D, eine Massierung der Teile von 1:200: glatte Flügelquerschnitte, 30-mm-Bandrollen und Scherenstäbe; die Anschläge','Der vereinfachte Flügel hat glatte Querschnitte, 30-mm-Bandrollen und 50-mm-Scherenstäbe. Die Anschläge')],
'panel-radiator':[('3D only, a massing of the 1:200 parts: two flat 30 mm water panels flank the convectors under a closed 30 mm top plate; no side covers and no slots.', 'Two flat 40 mm water panels flank the convectors under a closed 40 mm top plate. Side covers and slots are omitted.'),('Nur 3D, eine Massierung der Teile von 1:200: zwei ebene 30-mm-Heizplatten fassen die Konvektoren unter einer geschlossenen 30-mm-Abdeckplatte; ohne Seitenblenden und Schlitze.', 'Zwei ebene 40-mm-Heizplatten fassen die Konvektoren unter einer geschlossenen 40-mm-Abdeckplatte. Seitenblenden und Schlitze entfallen.')],
'domestic-cat':[(' (digital only, the print drawing of this scale is unavailable)',''),(' (nur digital, die Druckzeichnung dieses Maßstabs entfällt)','')],
'herring-gull':[(', authored anew for the digital model; the drawing is unavailable because the standing bird is 0.7 mm high on paper.', '. The standing bird measures 0.7 mm on paper.'),(', für das digitale Modell neu verfasst; die Zeichnung entfällt, weil der stehende Vogel auf dem Papier 0,7 mm hoch ist.', '. Der stehende Vogel ist auf dem Papier 0,7 mm hoch.')]
}.items():
 p,a=get(n)
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 patches=[]
 for b in doc['asset']['volumes']['200' if n=='used-microwave-oven' else '500']['decisions']:
  for lang in ['en','de']:
   for x,y in changes:b[lang]=b[lang].replace(x,y)
 save()
