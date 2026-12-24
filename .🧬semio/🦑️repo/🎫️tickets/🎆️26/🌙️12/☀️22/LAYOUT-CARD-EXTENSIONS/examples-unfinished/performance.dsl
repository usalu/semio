semio layout.layout.dsl v1
schema=layout.layout name="Construction log / Bautagebuch" grid=baseline-grid=14 baseline-offset=48 snap-to-baseline=true paragraph-styles=[
 { id=display name="Display / Titel" font-family="Anta" font-size=24 font-weight=400 leading=27.6 tracking=0 alignment=left }
 { id=heading name="Heading / Überschrift" font-family="Anta" font-size=15 font-weight=400 leading=18.75 tracking=0 alignment=left }
 { id=body name="Body / Fliesstext" font-family="Layout Sans" font-size=10 font-weight=400 leading=14 tracking=0 alignment=left }
 { id=caption name="Caption / Bildlegende" font-family="Layout Sans" font-size=8 font-weight=400 leading=11 tracking=0 alignment=left }
] character-styles=[
 { id=accent name="Accent / Akzent" color=0.6275,0.2902,0.2039,1 font-weight=700 }
 { id=emphasis name="Emphasis / Betonung" italic=true }
 { id=quiet name="Quiet / Zurückhaltend" color=0.4196,0.4471,0.502,1 }
] stories=[
 { id=running content="Construction log / Bautagebuch  ·  Studio Lindenhof"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 30 caption accent
30 52 caption quiet
} }
 { id=p01-title content="1 · Site survey / Bestandsaufnahme"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 35 heading _
} }
 { id=p01-en content="Day 1. Site survey: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: soil and water."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 200 body _
200 206 body emphasis
206 221 body _
} }
 { id=p01-de content="Tag 1. Bestandsaufnahme: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Boden und Wasser."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 217 body _
217 225 body emphasis
225 242 body _
} }
 { id=p02-title content="2 · Soil and water / Boden und Wasser"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 38 heading _
} }
 { id=p02-en content="Day 2. Soil and water: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: foundations."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 203 body _
203 209 body emphasis
209 221 body _
} }
 { id=p02-de content="Tag 2. Boden und Wasser: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Fundamente."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 217 body _
217 225 body emphasis
225 236 body _
} }
 { id=p03-title content="3 · Foundations / Fundamente"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 29 heading _
} }
 { id=p03-en content="Day 3. Foundations: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: timber order."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 200 body _
200 206 body emphasis
206 219 body _
} }
 { id=p03-de content="Tag 3. Fundamente: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Holzbestellung."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 211 body _
211 219 body emphasis
219 234 body _
} }
 { id=p04-title content="4 · Timber order / Holzbestellung"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 34 heading _
} }
 { id=p04-en content="Day 4. Timber order: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: posts."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 201 body _
201 207 body emphasis
207 213 body _
} }
 { id=p04-de content="Tag 4. Holzbestellung: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Pfosten."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 215 body _
215 223 body emphasis
223 231 body _
} }
 { id=p05-title content="5 · Posts / Pfosten"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 20 heading _
} }
 { id=p05-en content="Day 5. Posts: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: beams."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 194 body _
194 200 body emphasis
200 206 body _
} }
 { id=p05-de content="Tag 5. Pfosten: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Balken."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 208 body _
208 216 body emphasis
216 223 body _
} }
 { id=p06-title content="6 · Beams / Balken"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 19 heading _
} }
 { id=p06-en content="Day 6. Beams: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: braces."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 194 body _
194 200 body emphasis
200 207 body _
} }
 { id=p06-de content="Tag 6. Balken: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Streben."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 207 body _
207 215 body emphasis
215 223 body _
} }
 { id=p07-title content="7 · Braces / Streben"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 21 heading _
} }
 { id=p07-en content="Day 7. Braces: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: rafters."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 195 body _
195 201 body emphasis
201 209 body _
} }
 { id=p07-de content="Tag 7. Streben: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Sparren."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 208 body _
208 216 body emphasis
216 224 body _
} }
 { id=p08-title content="8 · Rafters / Sparren"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 22 heading _
} }
 { id=p08-en content="Day 8. Rafters: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: roofing."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 196 body _
196 202 body emphasis
202 210 body _
} }
 { id=p08-de content="Tag 8. Sparren: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Dachdeckung."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 208 body _
208 216 body emphasis
216 228 body _
} }
 { id=p09-title content="9 · Roofing / Dachdeckung"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 26 heading _
} }
 { id=p09-en content="Day 9. Roofing: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: gutters."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 196 body _
196 202 body emphasis
202 210 body _
} }
 { id=p09-de content="Tag 9. Dachdeckung: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Dachrinnen."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 7 body accent
7 212 body _
212 220 body emphasis
220 231 body _
} }
 { id=p10-title content="10 · Gutters / Dachrinnen"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 26 heading _
} }
 { id=p10-en content="Day 10. Gutters: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: floor joists."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 197 body _
197 203 body emphasis
203 216 body _
} }
 { id=p10-de content="Tag 10. Dachrinnen: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Bodenbalken."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 212 body _
212 220 body emphasis
220 232 body _
} }
 { id=p11-title content="11 · Floor joists / Bodenbalken"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 32 heading _
} }
 { id=p11-en content="Day 11. Floor joists: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: floor boards."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 202 body _
202 208 body emphasis
208 221 body _
} }
 { id=p11-de content="Tag 11. Bodenbalken: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Bodenbretter."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 213 body _
213 221 body emphasis
221 234 body _
} }
 { id=p12-title content="12 · Floor boards / Bodenbretter"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 33 heading _
} }
 { id=p12-en content="Day 12. Floor boards: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: steps."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 202 body _
202 208 body emphasis
208 214 body _
} }
 { id=p12-de content="Tag 12. Bodenbretter: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Stufen."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 214 body _
214 222 body emphasis
222 229 body _
} }
 { id=p13-title content="13 · Steps / Stufen"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 20 heading _
} }
 { id=p13-en content="Day 13. Steps: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: railing."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 195 body _
195 201 body emphasis
201 209 body _
} }
 { id=p13-de content="Tag 13. Stufen: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Geländer."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 208 body _
208 216 body emphasis
216 226 body _
} }
 { id=p14-title content="14 · Railing / Geländer"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 25 heading _
} }
 { id=p14-en content="Day 14. Railing: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: lighting."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 197 body _
197 203 body emphasis
203 212 body _
} }
 { id=p14-de content="Tag 14. Geländer: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Beleuchtung."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 211 body _
211 219 body emphasis
219 231 body _
} }
 { id=p15-title content="15 · Lighting / Beleuchtung"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 28 heading _
} }
 { id=p15-en content="Day 15. Lighting: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: planting."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 198 body _
198 204 body emphasis
204 213 body _
} }
 { id=p15-de content="Tag 15. Beleuchtung: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Bepflanzung."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 213 body _
213 221 body emphasis
221 233 body _
} }
 { id=p16-title content="16 · Planting / Bepflanzung"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 28 heading _
} }
 { id=p16-en content="Day 16. Planting: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: drainage."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 198 body _
198 204 body emphasis
204 213 body _
} }
 { id=p16-de content="Tag 16. Bepflanzung: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Entwässerung."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 213 body _
213 221 body emphasis
221 235 body _
} }
 { id=p17-title content="17 · Drainage / Entwässerung"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 30 heading _
} }
 { id=p17-en content="Day 17. Drainage: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: handover."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 198 body _
198 204 body emphasis
204 213 body _
} }
 { id=p17-de content="Tag 17. Entwässerung: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Übergabe."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 215 body _
215 223 body emphasis
223 233 body _
} }
 { id=p18-title content="18 · Handover / Übergabe"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 26 heading _
} }
 { id=p18-en content="Day 18. Handover: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: maintenance."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 198 body _
198 204 body emphasis
204 216 body _
} }
 { id=p18-de content="Tag 18. Übergabe: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Unterhalt."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 211 body _
211 219 body emphasis
219 229 body _
} }
 { id=p19-title content="19 · Maintenance / Unterhalt"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 29 heading _
} }
 { id=p19-en content="Day 19. Maintenance: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: reuse."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 201 body _
201 207 body emphasis
207 213 body _
} }
 { id=p19-de content="Tag 19. Unterhalt: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Wiederverwendung."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 211 body _
211 219 body emphasis
219 236 body _
} }
 { id=p20-title content="20 · Reuse / Wiederverwendung"
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 30 heading _
} }
 { id=p20-en content="Day 20. Reuse: we checked the drawings against the site, measured twice and noted every change. The crew of three worked from eight to five. Material arrived on time and was stacked under cover. Next: site survey."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 195 body _
195 201 body emphasis
201 213 body _
} }
 { id=p20-de content="Tag 20. Wiederverwendung: Wir haben die Pläne vor Ort geprüft, zweimal gemessen und jede Änderung notiert. Drei Personen arbeiteten von acht bis siebzehn Uhr. Das Material kam pünktlich und wurde gedeckt gelagert. Danach: Bestandsaufnahme."
 style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {
0 8 body accent
8 218 body _
218 226 body emphasis
226 243 body _
} }
] links=[
 { id=facade path=facade.png hash="" width=1800 height=1200 dpi=300 state=ready proxy-data-url="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAABwgAAASwCAIAAABggIlUAABIcElEQVR42uzdIVKzwbqF0W9QGQKKQlAIhoFCMxYkkmIQWBgDAhWBwSMwiIgg0unee1WtEbD/9H2/p845d3v72AMAAAAAVNn8CQAAAAAAYRQAAAAAQBgFAAAAABBGAQAAAACEUQAAAAAAYRQAAAAAQBgFAAAAABBGAQAAAACEUQAAAAAAYRQAAAAAQBgFAAAAABBGAQAAAACEUQAAAAAAYRQAAAAAQBgFAAAAABBGAQAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAGEUAAAAAEAYBQAAAAAQRgEAAAAAhFEAAAAAAGEUAAAAAEAYBQAAAAAQRgEAAAAAhFEAAAAAAGEUAAAAAEAYBQAAAAAQRgEAAAAAhFEAAAAAAGEUAAAAAEAYBQAAAAAQRgEAAAAAYRQAAAAAQBgFAAAAABBGAQAAAACEUQAAAAAAYRQAAAAAQBgFAAAAABBGAQAAAACEUQAAAAAAYRQAAAAAQBgFAAAAABBGAQAAAACEUQAAAAAAYRQAAAAAQBgFAAAAABBGAQAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAGHUXwEAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAABAGAUAAAAAEEYBAAAAAIRRAAAAAABhFAAAAAAQRgEAAAAAhFEAAAAAAGEUAAAAAEAYBQAAAAAQRgEAAAAAhFEAAAAAAGEUAAAAAEAYBQAAAAAQRgEAAAAAhFEAAAAAAGEUAAAAAEAYBQAAAAAQRgEAAAAAhFEAAAAAAGEUAAAAABBGAQAAAACEUQAAAAAAYRQAAAAAQBgFAAAA4GP/9Xx7Ov68IIwCAAAAhGdQqRSEUQAAAAAlVCcFYRQAAABADBVJQRgFAAAAEENFUhBGAQAAANp7qEIKwigAAABAbw9VSEEYBQAAAOjtoQopCKMAAACAJIo8ijDqrwAAAABIovIoCKMAAAAAeqhCCsIoAAAAgCQqj4IwCgAAACCJyqMgjAIAAABIovIoCKMAAAAAkqg8CsIoAAAAgCqqjYIwCgAAACCJyqMgjAIAAABIovIoCKMAAAAAqqg2CsIoAAAAgCIpj4IwCgAAAKiiaKMgjAIAAACSKPIoCKMAAACAKoo2CsIoAAAAoIoij4IwCgAAAEiiaKMIowAAAACqKNoowigAAACAKoo2ijAKAAAAIIkijyKMAgAAAKiiaKMIowAAAACqKNoowigAAACAKqqNgjAKAAAAoIpqoyCMAgAAAKoo2igIowAAAIAqijYKwigAAACgiqKNgjAKAAAAqKJooyCMAgAAAKoo2igIowAAAIAqijYKwigAAACgiqKNgjAKAAAAqKJoowijAAAAAKoo2ijCKAAAAIAqijaKMAoAAACgiqKNIowCAAAACKMIowijAAAAAKoo2ijCKAAAAKCKgjaKMAoAAACooqCNIowCAAAAwihoowijAAAAgCqKMArCKAAAAKCKoo2CMAoAAACoomijIIwCAAAAwijCKAijAAAAgCqKNgrCKAAAAKCKoo2CMAoAAAAIowijCKMAAAAAqijaKMIoAAAAgCqKNoowCgAAACCMIowijAIAAAAIdmijCKMAAACAMArCKMIoAAAAoIqCNoowCgAAAKiioI0ijAIAAADCKAijCKMAAACAKgraKMIoAAAAIIyCMIowCgAAAKiiaKN+iQijAAAAgDCKMArCKAAAAKCKoo2CMAoAAAAIowijIIwCAAAAqijaKMIoAAAAgDCKMIowCgAAACCMIowijAIAAACqqBKHNoowCgAAAAijIIwijAIAAACqKGijCKMAAACAMArCKMIoAAAAoIqCNoowCgAAAAijIIwijAIAAADCKAijCKMAAACAKgraKMIoAAAAIIyCMIowCgAAAAijIIwijAIAAACqKNooCKMAAACAMIowCsIoAAAAIIwijCKMAgAAAKiiaKMIowAAAADCKMIowigAAAAgjIIwijAKAAAACKMgjCKMAgAAAKooaKMIowAAAIAwCsIowigAAAAgjIIwijAKAAAACKMgjCKMAgAAAKooaKMIowAAAIAwCsIowigAAAAgjIIwijAKAAAACKMgjCKMAgAAAMIo+AkjjAIAAACqKNooCKMAAACAMIowijDqTwAAAAAIowijCKMAAACAMCqrIYwijAIAAADCKAijCKMAAACAMArCKMIoAAAAoIqCNoowCgAAAAijIIwijAIAAADCKAijCKMAAACAMArCKMIoAAAAIIyCMIowCgAAAAijIIwijAIAAADCKAijCKMAAACAMArCKMIoAAAAIIyCMIowCgAAAAijCKMgjAIAAADCKMIoCKMAAACAMIowijAKAAAACKOCGsIowigAAAAgjIIwijAKAAAACKMgjCKMAgDAvz1e7n75UwAIo6CNIowCAFCURP/yZwEQRkEVRRgFAKAoicqjAMIoCKMIowAAlCZReRRAGAVhFGEUAIDSJCqPAgijIIwijAIAUJpE5VEAYRSEUYRRAABKk6g8CiCMgjCKMAoAQGkSlUcBhFEQRhFGAQAoTaLyKIAwCsIowigAAKVJVB4FEEZBGEUYBQCgNInKowDCKAijCKMAAJQmUXkUQBgFYRRhFACA0iSqkAIIoyCMIowCAFDaQ+VRAGEUhFGEUQAAepOoPAogjIIwijAKAEBpEpVHAYRREEYRRgEAKE2i8iiANgp+yAijAACUJlF5FEAYRRgFYRQAgNIkKo8CCKMIoyCMAgBQmkTlUQBhFGEUhFEAAEqTqDwKIIwijIIwCgAgiSKPAgijCKMIowAASKLyKADaKKoowigAAJKoPAogjIIwijAKAIAkKo8CCKMgjCKMAgCghyqkAMIoCKMIowAASKLyKIAwCsIowigAAJKoPAqgjYIqijAKAIAkKo8CCKMgjCKMAgAgicqjAMIoCKMIowAASKLyKIAwCsIowigAAJKoPAqgjYIqijAKACCJIo8CCKMgjCKMAgBIosijAMIoCKMIowAAkijyKIAwijAKwigAgCSKPAqgjaKKgjAKACCJIo8CCKMIowijAABIoiikAMIowijCKAAAeijyKIA2iiqKMAoAgCSKPAoIoyCMIowCACCJIo8CwigIowijAABIosijgDYKqijCKAAAkijyKCCMgjCKMAoAIImCPAoIoyCMIowCAEiiII8C2iioogijAACSKMijgDAKwijCKACAJIo8CqCNgiqKMAoAIIkijwIIoyCMIowCAEiiyKMA2iiqKAijAACSKPIogDCKMArCKACAHopCCiCMIoyCMAoAIIkijwJoo6iiCKMAAEiiyKMAwijCKMIoAACSKPIogDaKKoowCgAgiUpvyKMAwijCKMIoAIAkCvIooI2CKoowCgAgiYI8CgijIIwijAIASKIgjwLaKKiiCKMAAJIoyKOAMArCKMIoAIAkCvIooI2CKoowCgAgiYI8CmijoIoijAIASKIgjwLCKAijCKMAAJIoKKSANooqCsIoAIAeCvIoIIwijIIwCgAgiYI8CmijqKIgjAIAqF0gjwLaKKooCKMAgCQKyKOAMIowijDqrwAASKKAPApoo6iiCKMAAJIoII8C2iiqKMIoAIAkCsijgDCKMIowCgAgiYI8CqCNoooijAIASKIgjwJoo6iiCKMAAJIoyKOANqruIYwijAIASKIgjwLCKKiiCKMAAJIoyKOANgqqKMIoAIAeCgopoI2iivrVIIwCAEiiII8C2iiqKAijAIAkCsijgDCKMArCKAAgiQLyKKCNooqCMAoASKKAPApoo6iiIIwCAJIoII8C2iiqKAijAIAkCsijgDaKKgrCKAAgiQLyKKCNoooijAIASKKAPApoo6iiCKMAAJIoII8C2iiqKMIoAIAkCsijgDaKKoowCgAgiQLyKKCNoooijAIASKKAQgpoo6iiCKMAgB4KII8C2qgq6l87wigAIIkCyKOANqqKgjAKAEiiAPIoaKPqoSoKwigAIIkCyKOgjaKKgjAKAEiiAPIoaKOooiCMAgCSKIA8CvIokigIowCAJArIo4A2iioKwigAIIkC8iigjaKKgjAKAEiigDwKyKOooiCMAgCSKCCPAtookijCKACAJArIo4A2iiqKMAoASKIA8iggjyKJIowCAHoogEIKaKOoogijAIAkCiCPAvKoJArCKAAgiQLIo4A2qoqCMAoASKIA8iggj0qiIIwCAJIogDwKyKOSKAijAIAkCiCPAtqoKgrCKAAgiQLIo4A8KomCMAoASKIA8iggj0qiIIwCAJIogDwKyKOSKAijAIAkCiCPAvKoJArCKABIogDIo4BCqoeCMAoAkigA8iggj0qiIIwCgCQKgEIK8qgkCsIoAKCHAiCPgkKqh4IwCgBIogDIo6CQ6qEgjAIAkigA8igopHooCKMAgCQKgDwKIqkYCsIoACCJAiCPgkgqhoIwCgBIogDyKKCTKqEgjAIAkiiAPApIpTIoCKMAgCQKII8CAMIoAEiiAMijAIAwCgCSKADyKAAgjAKAJAqAPAoACKMAIIkCII8CAMIoAOihACikAIAwCgCSKADyKAAgjAKAJAqAPAoAwigAIIkCII8CgDAKAEiiAMijACCMAgCSKADyKAAIowCAJAqAPAoAwigASKIAII8CgDAKAJIoAMijACCMAoAkCgDyKAAIowAgiQKAPAoAwigASKIAII8CgDAKAJIoACikACCMAoAeCgDyKAAIowAgiQKAPAoAwigASKIAII8CgDAKAJIoAMijACCMAoAkCoA8CgDCKABIogAgjwKAMAoAkigAyKMAIIwCgCQKAPIoAAijACCJAoA8CgDCKABIogAgjwKAMAoAkigAyKMAIIwCgCQKAPIoAAijAKCHAoBCCgDCKABIogAgjwKAMAoAkigAyKMAIIwCgCQKAPIoAAijAEiiAIA8CgDCKACSKAAgjwKAMAqAJAoAyKMAIIwCIIkCAPIoAMKoPwEAkigAII8CIIwCgCQKAMijAAijACCJAgDyKADCKABIogCAPAqAMAoAkigAoJACIIwCgB4KAMijAAijACCJAgDyKADCKACSqA9CAEAeBUAYBUASBQDkUQAQRgGQRAEAeRQAhFEAJFEAQB4FAGEUAEkUAJBHAUAYBUASBQDkUQAQRgGQRAEAeRQAhFEAJFEAQB4FAGEUAEkUAJBHARBGAUASBQDkUQCEUQDQQwEAhRQAYRQAfIMBAPIoAMIoAJIoAIA8CoAwCoAkCgAgjwIgjAIgiQIAyKMACKMASKIAAPIoAMIoAJIoAIA8CoAwCoAkCgAgjwIgjAIgiQIAyKMACKMASKIAAPIoAMIoAJIoAIA8CoAwCoAkCgAgjwIgjAIgiQIAKKQACKMAeigAAPIogDAKgCQKAIA8CiCMAiCJAgDIowAIowBIogAA8igAwigAkigAgDwKgDAKgCQKACCPAiCMAiCJAgDIowAIowBIogAA8igAwigAkigAgDwKgDAKgCQKACCPAiCMAiCJAgDIowAIowCSKAAA8igAwiiAHgoAgEIKgDAKIIkCACCPAiCMAkiiAADIowAIowCSKAAA8iiAMAqAJAoAgDwKIIwCIIkCACCPAgijAEiiAADIowDCKACSKAAA8iiAMAqAJAoAgDwKIIwCIIkCACCPAgijAJIoAADIowDCKIAkCgAA8iiAMAogiQIAgEIKIIwC6KEAACCPAgijAJIoAADyKADCKIAkCgCAPAqAMAogiQIAII8CIIwCSKIAAMijAAijAJIoAADyKIAwCoAkCgCAPAogjAIgiQIAII8CCKMAkigAAMijAMIogCQKAADyKIAwCiCJAgCAPAogjAJIogAAII8CCKMAeigAACikAMIogCQKAADyKIAwCiCJAgCAPAogjAJIogAAII8CCKMAkigAAMijAMIogCQKAADyKIAwCiCJAgCAPAogjAKSKAAAII8CCKOAJAoAAMijgDDqrwBIogAAgDwKCKMAkigAACCPAsIogCQKAADIo4AwCiCJAgAACikgjALooQAAII8CCKMAkigAAMijAMIowDmT6N0VAABwLHkUEEYBQv5Tok5bAAAYE0blUUAYBZjovzjvtAUAgJFhVB4FhFGAKf63RJ22AAAwPozKo4AwCnDm//dKTlsAADhXGJVHAWEU4AxJVBgFAIAZwqg8CgijAEOTqDAKAADzhFF5FBBGAQYlUWEUAABmC6PyKCCMApKoMAoAAKVhVB4FhFFAEhVGAQCgNIzKo4AwCnBCTlsAADieLwhAGAUQRgEAQBgFEEYBhFEAABBGAYRRAGEUAACEUQBhFEAYBQAAYRRAGAUQRgEAQBgFEEYBhFEAABBGAYRRAGEUAACEUQBhFEAYBQAAYRRAGAUQRgEAQBgFEEYBhFEAABBGAYRRAGEUAACEUQBhFEAYBQAAYRRAGAWEUQAAQBgFEEYBYRQAABBGAWEUQBgFAACEUUAYBRBGAQBAGAUQRgGEUQAAEEYBhFEAYRQAAIRRAGEUQBgFAABhFEAYBUgPoy8P1wM4zY1lLGMZC2MZy1jGEkYBhFEAYRRjGctYxsJYxjKWsYRRAGEUQBjFWMYylrEwlrGMZSxhFEAYBRBGMZaxjGUsjGUsYxlLGAUQRgFh1CmMsYxlLGMZy1jGMpaxhFEAYRQQRp3CvluMZSx/amMZy1jGwljCKCCMAgijTmHfLcYyFsYylrGMhbGEUUAYBRBGfbf4bjGWsTCWsYxlLIRRAGEUQBj13eK7xVjGwljGMpaxEEYBhFEAYdR3i+8WYxkLYxnLWMYyljAKIIwCNBpzCvs7G8tYxjIWxjKWsYwFgDAK4BTGWMYylrEwlrGMZSwAhFEApzDGMpaxjIWxjGUsYwEgjAI4hTGWsYxlLIxlLGMZCwBhFMApjLGMZSxjGctYxjKWsQAQRgGcwsYylrH8qY1lLGMZC2MBCKMAOIWNZSxjYSxjGctYGAtAGAXAKWwsYxkLYxnLWMbCWADCKABOYWMZy1gYy1jGMhbGAhBGAXAKG8tYxsJYxjKWsYxlLABhFMAp7BQ2lrGMZSxjGcuf2ljGMhaAMArgFHYKGwtjGctYxsJYxjIWgDAK4BR2ChsLYxnLWMbCWMYyFoAwCuAUdgobC2MZy1jGwljGMhaAMArgFHYKGwtjGctYxjKWsYxlLABhFMAp7BQ2lrGMZSx/Z2MZy1jGAkAYBXAKYyxjGctYGMtYxjIWAMIogFMYYxnLWMbCWMYylrEAEEYBnMIYy1jGMhbGMpaxjAWAMArgFMZYxjKWsTCWsYxlLACEUQCnsLGMZSxjGctYxjKWP7WxAIRROOjm/mI8f3acwk5hY2EsYxnLWBjLWMYCEEaJDaCCKU5hp7CxMJaxjGUsjGUsYwEIo8igUilOYaewsTCWsYxlLIxlLGMBCKMooTopTmGnsLGMZSxjGctYxjKWsYwFIIyihOqkOIUxlrGMZSyMZSxjGQsAYRQxVCTFKYyxjGUsY2EsYxnLWAAIo2IoIilOYYxlLGMZC2MZy1jGAkAY1UNRSHEKYyxjGctYGMtYxjIWAMKoHopCilPYWMYylrGMZSxjGctYxgJAGNVDUUhxChvLWMbCWMYylrEwFoAwih6KQopT2FjGMhbGMpaxjIWxAIRR9FCFFJzCxjKWsTCWsYxlLIwFIIyihyqk4BQ2lrGMhbGMZSxjYSwAYRRJVB7FKewUNpaxjGUsYxnLWMYylrEAhFEkUXkUp7BT2FgYy1jGMhbGMpaxAIRR9FCFFKewU9hYGMtYxjIWxjKWsQCEUUkUeRSnsFPYWBjLWMYyFsYylrEAhFFJFHkUp7BT2FgYy1jGMhbGMpaxAIRRSRR5FKewU9hYxjKWsYxlLGMZy1jGAhBGJVHkUZzCGMtYxjIWxjKWsYwFgDAqiSKP4hTGWMYylrEwlrGMZSwAhFFJFHkUpzDGMpaxjIWxjGUsYwEgjEqiyKM4hTGWsYxlLIxlLGMZCwBhVBJFHsUpbCxjGctYxjKWsYxlLGMBIIxKosijOIWNZSxjYSxjGctYGAtAGEUVRRvFKWwsYxkLYxnLWMbCWADCKJIo8ihOYWMZy1gYy1jGMhbGAhBGJVE5D3kUp7CxjGUsjGUsYxkLYwEIo6ooaKM4hY1lLGMZy1jGMpaxjGUsAGFUEgV51CnsFDaWP7WxjGUsY2EsYxkLQBiVREEedQo7hY2FsYxlLGNhLGMZC0AYVUVBG3UKO4WNhbGMZSxjYSxjGQtAGJVEQR51CjuFjYWxjGUsY2EsYxkLQBhVRUEbdQo7hY1lLGMZy1jGMpaxjGUsAGFUFUUbxSns72wsYxnLWBjLWMYyFgDCqCSKPIpTGGMZy1jGwljGMpaxABBGVVG0UZzCGMtYxjIWxjKWsYwFgDCqiiKP4hTGWMYylrEwlrGMZSwAhFFJFG0UpzDGMpaxjGUsYxnLWMYCQBhVRdFGcQoby1jG8qc2lrGMZSyMBSCMqqKgjeIUNpaxjIWxjGUsY2EsAGFUEgV5FKewsYxlLIxlLGMZC2MBCKOqKGijOIWNZSxjYSxjGctYGAtAGFVFQRvFKWwsYxkLYxnLWMYylrEAhFFVFLRRp7BT2FjGMpaxjGUsf2pjGctYAMKoKgraqFPYKWwsjGUsYxkLYxnLWADCqCQK8qhT2ClsLIxlLGMZC2MZy1gAwqgqCtqoU9gpbCyMZSxjGQtjGctYAMKoKgraqFPYKWwsjGUsYxnLWMYylrEAhFFVFLRRp7BT2FjGMpax/J2NZSxjGQsAYVQVBW3UKYyxjGUsY2EsYxnLWAAIo6ooaKNOYYxlLGMZC2MZy1jGAqA5jAphoI06hTGWsYxlLIxlLGMZC4CuMCqBgTbqFMZYxjKWsTCWsYxlLAC6wqj4BdqoUxhjGctYxsJYxjKWsQDoCqOyF2ijTmGMZSxjGQtjGctYxgKgK4wKXqCNOoUxlrGMZSyMZSxjGQuArjAqdYE26hTGWMYylrEwlrGMZSwAusKoyAXaqFMYYxnLWMbCWMYylrEA6Aqj8hZoo05hjGUsYxkLYxnLWMYCoCuMClugjTqFMZaxjGUsjGUsYxkLgK4wKmmBNuoUxljGMpaxMJaxjGUsALrCqJgF2qhTGGMZy1jGwljGMpaxAOgKozIWaKNOYYxlLGMZC2MZy1jGAqArjApYoI06hTGWsYxlLIxlLGMZCwBhFBBGncIYy1jGMhbGMpaxjAVAdBiVrkAbdQpjLGMZy1gYy1jGMhYAXWFUtAJt1Cns72wsYxnLWBjLWMYyFgBdYVSuAm3UKewUNpaxjGUsf2djGctYxgKgK4wKVaCNOoWdwsYylrGMZSxjGctYxvJ3BugKoxIVaKNOYaewsYxlLGMZy1jGMpaxjAUgjALCqFMYYxnLWMbCWMYylrEAiA6j4hRoo05hp7CxjGUsYxnLWMYylrGMBdAVRmUp0Eadwk5hYxnLWMYylrGMZSxjGQugK4wKUqCNOoWdwsbCWMYylrGMZSxjGQtAGAW0UaewU9hYxjKWsfypjWUsYxkLgOgwqkOBMOoUdgobC2MZy1jGwljGMhZAVxgVoUAbdQo7hY2FsYxlLGNhLGMZC6ArjMpPoI06hZ3CxsJYxjKWsTCWsYwFIIwCwqhT2ClsLGMZy1jGMpaxjGUsYwFEh1HhCbRRp7BT2FgYy1jGMhbGMpaxYJKC5E8tjKqigP+r4BQ2lrGMhbGMZSxjYSzQi3wXC6OqKGijOIWNZSxjYSxjGctYGAs0It/IwqgwCsIoTmFjGctYxjKWsYxlLGMZC0Qhgwqjqihoo05hp7Cx/KmNZSxjGQtjGctYUN2CDC2M+iWA990p7BQ2FsYylrGMhbGMZSzY+4hGGPWTAG+6U9gpbCyMZSxjGQtjGctYiKG+pikOo34M4DV3CjuFjYWxjGUsY2EsYxkLPdQ3NcIo4BF3CjuFjYWxjGUsY2EsYxkLPdTHNdFh1L978Hw7hZ3C84z19PrOAN9fnwf5y4zkGTyefy1eBi8DrkHQeXxfC6N+LYC32yksjCJ/yB/CKF4GLwOuQVB4fGULo342gCfbKSyMIn/IH8IoXgYvA65BJFF8awujfjngvXYKO4WFUeQPYVQYxcvgZXBguAbRQ/HFLYz6CYFn2insFBZGkT+EUWEUL4Mw6hp0DSKJ4rtbGPUrAm+0U9gpLIzKH/KHMCqM4mUQRl2DrkEkUXx6d4ZR/4LBA+0UdgoLo/KH/CGMCqN4GYRR16BrEEkUX9/CKOBpdgo7hYVR+UP+EEaFUS+Dl0EYdQ26BpFE8Q0eHUb9kwXvslPYKSyMyh/yhzAqjOJlEEZdg65BJFF8hgujgBfZKewUFkblD/lDGBVGvQxeBmHUNegaRBLFx3h0GPVvFDzHTmGnsDCK/CGMCqN4GYRR16BrEFUUH+PCKOAtdgo7hYVR+UP+EEaFUbwMwqhr0DWIJIpP8ugw6t8leIidwk5hYRT5QxgVRvEyCKOuQdcgkii+yoVRwBPsFHYKC6Pyh/whjAqjeBmEUdegaxBVFB/m0WHUv0XwBDuFncLCKPKHMCqM4mUQRl2DrkEkUXybC6OAx9cp7BQWRuUP+UMYFUbxMgijrkHXIKooPs+jw6h/f+DxdQo7hYVR5A9hVBjFyyCMugZdg0ii+EIXRgHPrlPYKSyMyh/yhzAqjOJlEEZdg65BVFF8pEeHUf/mwLPrFHYKC6PIH8KoMIqXQRh1DboGkUTxnS6MAh5cp7BTWBiVP+QPYVQYxcsgjLoGXYOoovhUjw6j/p0BVQ+uU1gYRf4QRoVRvAxeBgeGaxBVFF/rwqjfHiCMOoWFUeQPYVQYxcsgjAqjrkEkUXyw94VR/7aAtqfWKSyMIn8Io8IoXgYvgwPDNYgqig92YdQvEBBGncLCKPKHMCqM4mUQRoVR1yCqKL7Zy8Kof1JA4TvrFBZGkT+EUWEUL4OXwYHhGkQSxWe7MOrfEyCMOoWFUeQPYVQYxcsgjAqjrkFUUXy5C6OA59Up7BQWRpE/hFFhFC+DMOoadA2iiuLjPTiM+jcEdD6vTmFhFPlDGBVG8TJ4GRwYrkFUUXy8C6MAwqhTWBhF/hBGhVG8DMKoMOoaRBXF93tNGPVPB6h9W53CwijyhzAqjOJl8DI4MFyDqKL4fhdGAYRRp7AwivwhjAqjeBmEUWHUNYgqik/4jjDqXwzQ/LA6hYVR5A9hVBjFy+BlcGC4BpFE8RUvjAIIo05hYRT5QxgVRvEyCKPCqGsQVRQf8sIogDDqFBZGkT+EUWEUL4Mw6hp0DaK94Fs+L4z6JwKUv6dOYWEU+UMYFUbxMngZHBiuQVRRfMsLowDCqFNYGEX+EEaFUbwMwqgw6hpEFcXnvDAKIIw6hYVR5A9hVBjFyyCMCqOuQVQXfNGHhVH/LAAvqVNYGEX+EEaFUbwMXgYHhmsQVRRf9MIogDDqFBZGkT+EUWEUL4MwKoy6BhFG8UUvjAIIo05hYRT5QxgVRvEyCKPCqGsQyQUf9Ulh1L8GwDPqFBZGkT/kD2EUL4OXwYHhGkQVxUe9MAogjDqFhVHkD2FUGMXL4GVwYLgGUUXxXS+MAgijTmFhFPlDGBVG8TIIo8KoaxCxBZ/2SWHUvwDAA+oUFkaRP+QPYRQvg5cB1yCqKD7thVEAYdQpLIwifwijwiheBi+DA8M1iCqKr3thFEAYdQoLo8gfwqgwipdBGBVGXYPILPjATwqjVge0UaewMIr8IX8Io3gZvAy4BhFG8XUvjAIIo05hYRT5QxgVRvEyeBkcGK5BVFF84AujAMKoU1gYRf4QRoVRvAzCqDDqGkRjwTd+Uhg1NqCNOoWFUeQP+UMYxcvgZcA1iCoKq3/jC6OAR9MpLIwif8gfnkFh1MvgZcAziDAKdZ/5wijgxXQKC6PIH/KHZ1AY9TJ4GfAMooqCMOp3C3gxncLCKPKH/CGM4mXwMuAaRBWF9C/9ze8W8GI6hYVR5A/5wzMojHoZvAx4BlFFoe1LXxgFPJdOYWEU+UP+8AwKo14GLwOeQYRREEb9dAHPpVNYGEX+kD+EUbwMXgZcg6iikP6xL4wC3kqnsDCK/CF/eAaFUS+DlwHPIKoo1H3vb369gLfSKSyMIn/IH55BYdTL4GXAM4gwCsKoXy/grXQKC6PIH/KHMIqXwcuAaxBVFMK/94VRwEPpFBZGkT/kD8+gMOpl8DLgGUQVhbpPfmEU8Eo6hYVR5A/5wzMojHoZvAx4BhFGQRj1Gwa8kk5hYRT5Q/4QRvEyeBlwDaKKQvpX/+Y3DHglncLCKPKH/OEZFEa9DF4GPIOootD21S+MAp5Ip7Awivwhf3gGhVEvg5cBzyDCKAijfsaAJ9IpLIwif8gfwiheBi8DrkFUUUj/8BdGAe+jU1gYRf6QPzyDwqiXwcuAZxBhFIRRv2TA++gUFkaRP+QPYRQvg5cB1yCqKKR/+29+yYD30SksjCJ/yB+eQWHUy+BlwDOIKgpt3/7CKOBxdAoLo8gf8odnUBj1MngZ8AwijIIw6scMeBydwsIo8of8IYziZfAy4BpEFYX0z39hFPAyOoWFUeQP+cMzKIx6GbwMeAYRRkEY9XsGhFGnsDCK/CF/CKN4GbwMuAZRRSG9AAijgGfRKSyMIn/IH55BYdTL4GXAM4gwCsKo3zOgjTqFhVHkD/lDGMXL4GXANYgqCukFQBgFPItOYWEU+UP+8AwKo14GLwOeQYRREEb9pAFh1CksjCJ/yB/CKF4GLwOuQVRRSI8AwijgTXQKC6PIH/KHZ1AY9TJ4GfAMIoyCMOpXDQijTmFhFPlD/hBG8TJ4GXANoopCegcQRgEPolNYGEX+kD88g8Kol8HLgGcQYRSEUT9sQBh1CgujyB/yhzCKl8HLgGsQVRTSU4AwCngNncLCKPKH/OEZFEa9DF4GPIMIoyCM+mED2qhTWBhF/pA/hFG8DF4GXIMIoyCMAgijTmFhFPlD/hBG8TJ4GXANIp5AWAoQRgGvoVNYGEX+kD88g8Kol8HLgGcQYRSEUb9tQBh1CgujyB/yhzCKl8HLgGsQVRTSa4AwCngKncLCKPKH/OEZFEa9DF4GPIMIoyCM+nkDwqhTWBhF/pA/hFG8DF4GXIMIoyCMAgijTmFhFPlD/hBG8TJ4GXANIptAWBAQRgFh1CksjCJ/yB+eQWHUy+BlwDOIMArCqF84IIw6hYVR5A/5QxjFy+BlwDWIKgrpTUAYBYRRp7Awivwhf3gGhVEvg5cBzyDCKAijfuSAMOoUFkaRP+QPYRQvg5cB1yDCKAijAMKoU1gYRf6QP4RRvAxeBlyDCCYQlgWEUUAYdQoLo8gf8odnUBj1MngZ8AwijIIw6ncOCKNOYWEU+UP+EEbxMngZcA0imIAwCiCMOoWFUeQP+UMYxcvgZcA1iFoCYWVAGAWEUaewMIr8IX94BoVRL4OXAc8gwigIo37qgDDqFBZGkT/kD2EUL4OXAdcgagkIowDCqFNYGEX+kD+EUbwMXgZcg6glEBYHhFFAGHUKC6PIH/KHZ1AY9TJ4GfAMooqCMOrXDmijTmFhFPlD/hBG8TJ4GXANIpWAMAqgijqFhVHkD/lDGMXL4GXANYhUAsIogDDqFBZGkT/kD2EUL4OXAdegKgqs3QeEUUAYdQoLo8gf8odnUBj1MngZ8AwijIIw6gcPCKNOYWEU+UP+EEbxMngZcA2ik4AwCiCMOoWFUeQP+UMYxcvgZcA1iE4CwiiAMOoUFkaRP+QPYRQvg5cB16AqCqydCIRRQBh1CgujyB/yh2dQGPUyeBnwDCKMgjDqNw8Io05hYRT5Q/4QRvEyeBlwDSKSgDAKIIw6hYVR5A/5QxjFy+BlwDWIrzYQRgGEUaewMIr8IX8Io3gZvAy4BoVRQBgFEEadwsIo8ocwKoziZfAyODBcg6oosFQlEEYBYdQpLIwif8gfnkFh1MvgZcAziDAKwqifPSCMOoWFUeQP+UMYxcvgZcA1iEICwiiAMOoUFkaRP+QPYRQvg5cB16AwCgijAMKoU1gYRf6QP4RRvAxeBlyDwiggjAIIo05hYRT5QxgVRvEyeBkcGK5BVRRYKhQIo4Aw6hQWRpE/5A/PoDDqZfAy4BlEHgFh1C8fEEadwsIo8of8IYziZfAy4BpEHgFhFEAYdQoLo8gf8ocwipfBy4BrUBgFusKoHz+gijqFhVHkD/lDGMXL4GXANSiMAsIogDDqFBZGkT/kD2EUL4OXAdegMAoIowDCqFNYGEX+EEaFUbwMXgYHhmtQGAWEUQBh1CksjCJ/CKPCKF4GYVQYdQ2qosDkuUAYBYRRp7Awivwhf3gGhVEvg5cBzyDCCAijfv+AMOoUFkaRP+QPYRQvg5cB1yDCCAijBgCEUaewMIr8IX8Io3gZvAy4BoVRQBgFEEadwsIo8of8IYziZfAy4BoURoH0MOoJAFRRp7AwivwhfwijeBm8DLgGhVFAGAUQRp3Cwijyh/whjOJl8DLgGhRGAWEUQBh1CgujyB/CqDCKl8HL4MBwDQqjgDAKIIw6hYVR5A9hVBjFyyCMCqOuQWEUEEYBhFGnsDAqf8gfwqgwipdBGBVGXYPCKCCMAgijTmFhVP6QP4RRYdTL4GUQRoVR16AwCkweRr0CgCrqFBZGkT/kD2EUL4OXAdegMAoIowDCqFNYGEX+kD+EUbwMXgZcg8IoIIwCCKNOYWEU+UMYFUbxMngZHBiuQWEUEEYBhFGnsDCK/CGMCqN4GYRRYdQ1KIwCwiiAMOoUFkblD/lDGBVG8TIIo8Koa1AYBVYLox4CQBV1CgujyB/yhzCKl8HLgGtQGAWEUercXe1OxN/WA+cUdgoLo/IHwqgw6mXwMgijrkHXoDAKDE4HwijCKMKoU1gYRf6QPzyDwqiXwcuAZxA9BPwnRj0ECKMIo05hYRT5Q/4QRvEyeBlwDaKHgDDqIUAYRRh1CgujyB/yhzCKl8HLgGtQGAV6w6i3QBgVRlFFncLCKPKH/CGM4mXwMuAaFEYBYRRhVBhFGHUKC6PIH8KoMIqXwcvgwHANCqOAMIowKowijDqFhVHkD2FUGMXLIIwKo65BYRQQRhFGhVGEUaewMIr8IYwKo3gZhFFh1DUojALLh1HPgTAqjKKKOoWFUeQP+UMYxcvgZcA1KIwCwijCqDCKMOoUFkaRP4RRYRQvg5fBgeEaFEYBYRRhVBhFGHUKC6PIH8KoMIqXQRgVRl2DwiggjCKMCqMIo05hYRT5QxgVRvEyCKPCqGtQGAWWD6NeBGFUGEUVdQoLo8gf8ocwipfBy4BrUBgFhFGEUWEUYdQpLIwifwijwiheBi+DA8M1KIwCwijCqDCKMOoUFkaRP4RRYRQvgzAqjLoGhVEgL4x6FIRRYRRV1CksjCJ/yB/CKF4GLwOuQWEUEEYRRoVRhFGnsDCK/CGMCqN4GbwMDgzXoDAKCKMIo8IowqhTWBhF/hBGhVG8DMKoMOoaFEaBvDDqXRBGhVFUUaewMIr8IX8Io3gZvAy4BrVRYN2GIIwijCKM/rRjR0WxbFEQBUsoWjCCA5SgAD1YGD66p09VRqSAF5x+dfcsp7Awivwhf5hBYdQyWAbMIBoICKNGAWEUYdQpLIwif8gfwiiWwTLgGkQDAWHULiCMooo6hYVR5A/5QxjFMlgGXIPCKCCM2gVhVBhFGHUKC6PIH/KHMIplsAy4BoVRQBhFGBVGEUadwsIo8ocwKoxiGSyDA8M1KIwCO2HUNAijwijjVdQpLIwif8gfwiiWwTI4MFyDwiggjCKMCqMIo05hYRT5QxgVRrEMlsGB4RrURoEzMoIwijCKMOoUFkaRP+QPMyiMWgbLgBlEAAFh1DQgjKKKOoWFUeQP+UMYxTJYBlyDqB8gjJoGhFGEUaewMIr8IX8Io1gGy4BrUBgFhFHTIIwKowijTmFhFPlD/hBGsQyWAdegMArMh1HrIIwKo8xWUaewMIr8IX8Io1gGy+DAcA1qo8ChJUEYRRhFGHUKC6PIH/KHGRRGLYNlwAyifoAwah0QRlFFncLCKPKH/CGMYhksA65BpA8QRq0DwijCqFNYGEX+kD+EUSyDZcA1iN93IIwaCGFUGEUVdQoLo8gf8ocwimWwDLgGhVFAGDUQwqgwijDqFBZGkT+EUWEUy2AZHBiuQW0UOComCKMIowijTmFhFPlD/jCDwqhlsAyYQaQPEEYNBMIoqqhTWBhF/pA/hFEsg2XANYjuAcKogUAYRRh1CgujyB/yhzCKZbAMuAbRPUAYtRHCqDCKKuoUFkaRP+QPYRTLYBlwDWqjwNk9QRhFGEUYdQoLo8gf8ocZFEYtg2XADKJ7TMcKf0lh1EYgjKKKOoWFUeQP+cMMCqOWwTLgGkT0EEYRRm0EwijCqFNYGEX+kD+EUSyDZcA1iO4hjCKM2ghbI4yiijqFhVHkD/lDGMUyWAZcg8IowigFSUEYRRhFGHUKC6PIH/KHGRRGLYNlwAwiegijCKNmAmEUVdQpLIwif8gfwiiWwTLgGkTxEEYRRs0EwijCqFNYGEX+kD+EUSyDZcA1iOghjFKWFGImEEZRRZ3Cwijyh/xhBoVRy2AZMIMoHsIowqiZQBhFGHUKC6PIH/KHMIplsAy4BlE8hFGEUUuBMIoq6hQWRpE/5A9hFMtgGXANongIo3RVBWEUYRRh1CksjCJ/yB9mUBi1DJYBM4jiIYwijFoKhFFUUaewMIr8IX8Io1gGy4BrELlDGEUYtRQIowijTmFhFPlD/hBGsQyWAdcgiocwSllViKVAGEUVdQoLo8gf8ocZFEYtg2XADCJ3CKMIo5YCYRRh1CksjCJ/yB/CKJbBMuAaRPEQRimvCrEUCKOook5hYRT5Q/4wg8KoZbAMmEHkDmEUYdRYIIyiijqFhVHkD/lDGMUyWAZcg2gdwijCqLFAGEUYdQoLo8gf8ocwimWwDLgGkTuEUbrCQowFwiiqqFNYGEX+kD/MoDBqGSwDZhCtQxhFGDUWCKMIo05hYRT5Q/4QRrEMlgHXIHKHMEp5WIixQBhFFXUKC6PIH/KHGRRGLYNlwAyidQijCKP2AmEUVdQpLIwif8gfwiiWwTLgGkToEEYRRu0FwijCqFNYGEX+kD+EUSyDZcA1iNYhjNLVFmIvEEZRRZ3Cwijyh/xhBoVRy2AZMIMIHcIowqi9QBhFGHUKC6PIH/KHMIplsAy4BtE6hFHK20LsBcIoqqhTWBhF/pA/zKAwahksA2YQoUMYRRg1GQijqKJOYWEU+UP+EEaxDJYB1yBChzBKeV4QRhFGEUadwsIo8of8YQaFUctgGTCDCB3CKMKoyUAYRRV1CgujyB/yhzCKZbAMuAYROoRR2vNCTAbCKKqoU1gYRf6QP8ygMGoZLANmEJVDGEUYtRoIo6iiTmFhFPlD/hBGsQyWAdcgKocwSnlhEEYRRhFGncLCKPKH/GEGhVHLYBkwg6gcwijCqNVAGEUVdQoLo8gf8ocwimWwDLgGUTmEUdoLQ6wGwiiqqFNYGEX+kD/MoDBqGSwDZhCJQxhFGDUcCKMIo05hYRT5Q/4QRrEMlgHXIBKHMEp5YRBGEUZRRZ3Cwijyh/xhBoVRy2AZMIOoHMIoc4UhVgNhFFXUKSyMIn/IH2ZQGLUMlgEziMQhjCKMGg6EUYPlfHEKC6PIH/KHMIplsAy4BpE4hFHKI0MMB8IoqqhTWBhF/pA/zKAwahksA2YQfUMYRRg1HAijBgunsDCK/CF/CKNYBsuAaxCJQxilPDLEcCCMooo6hYVR5A/5wwwKo5bBMmAGkTiEUdYiQwwHwiiqqFNYGEX+kD/MoDBqGSwDZhB9QxhFGLUdCKPWCqewMIr8IX8Io1gGy4BrEH1DGKW8M8R2IIziQHEKC6PIH/KHGRRGLYNlwAyibwijrHWG2A6EUWuFU1gYRf6QP8ygMGoZLANmEHFDGEUYtR0Io9YKp7AwivwhfwijWAbLgGsQfUMYpbwzxHYgjFornMLCKPKH/GEGhVHLYBkwg+gbwihrnSG2A2HUWuEUFkaRP+QPMyiMWgbLgBlE3BBGEUbNB8KoqcIpLIwif8gfwiiWwTLgGkTcEEYpTw0xHwijpgqnsDCK/CF/mEFh1DJYBswg4oYwylpqiPlAGDVVOIWFUeQP+cMMCqOWwTJgBhE3hFGEUfOBMGqncAoLo8gf8ocwimWwDLgGUTaEUcprQywIwqidwiksjCJ/yB9mUBi1DJYBM4iyIYyyVhtiQRBG7RROYWEU+UP+MIPCqGWwDJhBlA1hlLXaEAuCMGqncAoLo8gf8ocZFEYtg2XADKJsCKOs1YZYEIRRO4VTWBhF/pA/zKAwahksA2YQWUMYRRg1IgijRgqnsDCK/CF/CKNYBsuAaxBZQxilPDjEiCCMGimcwsIo8of8YQaFUctgGTCDyBrCKGvBIUYEYdRI4RQWRpE/5A8zKIxaBsuAGUTWEEZZCw4xIgijRgqnsDCK/CF/mEFh1DJYBswgsoYwylpwyOfXRx/fqDA6rvL/68e65xT2d77usfwklj92mMHX+Vosg2XANYisIYyyEBxiRBBGjRROYWEU+UP+MIPCqGWwDJhBZA1hlLXgECOCMGqkcAoLo8gf8ocZFEYtg2XADCJrCKOsBYcYEYRRI4VTWBhF/pA/zKAwahksA2YQTUMYRRg1JQij5gmnsDCK/CF/CKNYBsuAaxBBQxilPDvElCCMmiecwsIo8of8YQaFUctgGTCDCBrCKGvZIaYEYdQ84RQWRpE/5A8zKIxaBsuAGUTQEEZZyw4xJQij5gmnsDCK/CF/mEFh1DJYBswggoYwylp2iClBGDVPOIWFUeQP+cMMCqOWwTJgBhE0hFHWskOsCcKobcIpLIwif8gfZlAYtQyWATOImiGMslYeYk0QRm0TTmFhFPlD/jCDwqhlsAyYQQQNYZS17BBTgjBqnnAKC6PIH/KHGRRGLYNlwAwiaAijrP2vFGvioxdGzRNOYWEU+UP+MIPCqGWwDJhB1AxhVHYQRq0JwqhtwiksjCJ/yB/CKJbBMuAaRM0QRpUHYdSaIIzaJpzCwijyh/whjGIZLAOuQdQMYVR5EEYNiq0RRg0TTmFhFPlD/hBGsQyWAdcgUoYwKj4IowbF1lgfw+QUdgoLo8gfwqgwimWwDA4M1yBShjAqPgijBsXWWB/D5BR2CgujyB/CqDCKZRBGXYOuQdQMYVR5EEYNiq2xPobJKewUFkblD/lDGBVGsQzCqGvQNYiUIYyKD8KoQRFGhVHD5BR2Cguj8of8IYwKo5bBMgijrkHXIFKGMCo+CKM2RRiVRHEKO4WFUfkDYVQYtQyWQRh1DboGkTKEUf1BGLUpwqhJwinsFBZG5Q+EUWHUMiCMugZdg+gYwqj+IIzaFGHUKuEURhiVPxBGhVHLgDDqGgQdQxjVH4RRsyKMmiScwgij8gfCqDBqGRBGXYMw3DGkCf1BGDUrwqhJwimMMCp/IIwKo5YBYdQ1CHMRQ5qQIIRRsyKMmiScwgij8gfCqDBqGRBGXYMw1zGkCf1BGDUrwqhJwimMMCp/IIwKo5YBYdQ1CHMRQ5qQIIRRyyKM2iOcwgij8gfCqDBqGRBGXYMwFzGkCQlCGLUswqg9wimMMCp/IIwKo5YBYdQ1CHMFQ5pQIYRR4yKMGiOcwgij8gfCqDBqGRBGXYMwVzCkCRVCGDUuwqgxwimMMCp/IIwKo5YBYdQ1CHMFQ5rwAQujxkUYNUY4hRFG5Q+EUWHUMiCMugZhLl+MpwmfrjBqX4RRS4RTGGFU/kAYFUYtA8KoaxAW88VsmvC5CqP2RRi1RDiFEUblD4RRYdQyIIy6BmE3XwymCZ+oMGpfhFFLhFMYYVT+QBgVRi0DwqhrENbzxVSa8FkKoyZGGDVDOIURRuUPhFFh1DIgjLoGQbsYCqM+RWHUxAijZginMMKo/IEwKoxaBoRR1yBoF0Nh1OcnjJoYYdQM4RT2pxZG5Q+EUWHUMiCMugZBuxgKoz45YdTKCKM2CKewU1gYlT8QRoVRy4Aw6hr0p0a7WAmjPjBhlA9h1AbhFHYKC6PyB8KoMGoZEEZdg65BhIudMOqjEkZ5biGtD6M+tm7XfcD3nMLX/fdP8Vgey2N5LI/lsTyWx/JYL/ILglPCRUGa8AkJoxxQSFvDqE9LGHUK+93isTwWHstjeSyPhccSRjm0WhydJnw2wihzW2N9EEb9bvG7BY/lsTyWx8JjeSxhFNViNoz6SIRRdrfG+iCM+t3idwsey2N5LI+Fx/JYwiiqxVoY9UkIoxw8N+eGUZ8Hwigey2N5LI+Fx/JYHstjCaNUVovnpwmvL4zSMDdnhVGfAcIoHstjeSyPhcfyWB7LYwmj1CeLZ6YJDy2M0jY6Dw+jHhphFI/lsTyWx8JjeSyP5bGEUdZ6xXPShAcVRmnenaeFUU+JMIrH8lgey2PhsTyWx/JYwijjveKNacKTCaMMTc97w6hnQhjFY3ksj+Wx8Fgey2N5LGEUseKNYdSjCKPsbtA9YdSfHWHU7xaPhcfyWB7LY+GxPJYwCi/W0ovCqD+1MAo3dSV/W47+gAEAoI9fEKz91vOXFEZBGMUHDAAA+JmGMIowCsIoPmAAABBGQRhFGMXW+BcXHzAAAAijIIwijGJrrA/CKAAACKMgjCKMYmusD8IoAAAIoyCMIoxia6wPwigAAAijIIwijKIrWR+EUQAAEEZBGEUYRRj150UYBQAAYRSEUYRRhFEQRgEAQBgFYRRhFGEUhFEAABBGQRhFGEUYBWEUAAD8TMNvPd88wijCKAijAADgZxp+6/nmEUYRRkEYBQAAP9PwW883jzCKMIoPGAAA8DMNv/V88wijCKP4gAEAAD/T8FvPNy+MgjCKDxgAAPAzDWEUYRSEUXzAAAAgjIIwijCKrfEvLj5gAAAQRkEYRRjF1lgffMAAACCMgjCKMIqtsT4IowAAIIwCCKPoSv7FRRgFAABhFEAYRVfyLy7CKAAACKMAwii6kn9xEUYBAEAYBRBGEUZBGAUAAGEUQBhFGAVhFAAAhFEAYRRhFIRRAAAQRgGEUYRREEYBAMDPNABhFGEUhFEAAPAzDUAYRRjFB+y6BQAAP9MAhFFAGAUAAIRRQBgFEEYBAABhFBBGAYRRAAAQRgGEUQBhFAAAhFEAYRQAgAa/P9+bPD0AgDDqrwAAoIpqowAACKMAAAijwigAAMIoAADCqDAKAIAwCgCAKqqNAgAgjAIAIIwKowAACKMAAKii2igAAMIoAADCqDAKAIAwCgCAMCqMAgAgjAIAoIpqowAACKMAAAijwigAAMIoAADCqDAKAIAwCgCAKqqNAgAgjAIAIIwKowAACKMAAKii2igAAMIoAIAwijAKAIAwCgAgjCKMAgAIowAAqKLaKAAAwigAAMKoMAoAgDAKAIAqqo0CACCMAgAgjAqjAAAIowAACKPCKAAAwigAAKqoNgoAgDAKAIAwKowCACCMAgAgjAqjAAAIowAAqKLaKAAAwigAAMKoMAoAgDAKAIAqqo0CACCMAgAgjAqjAAAIowAAwqjEKYwCACCMAgCoomijAAAIowAAwijCKACAMAoAgCqKNgoAIIwCACCMCqMAAAijAAAIo8IoAADCKAAAqqg2CgCAMAoAgDAqjAIAIIwCACCMCqMAAAijAACootooAADCKAAAwqgwCgCAMAoAgCqqjQIAIIwCACCMCqMAAAijAAAIo8IoAADCKAAAqqg2CgCAMAoAIIwijAIAIIwCAKiiaKMAAAijAADCKMIoAIAwCgCAMIowCgAgjAIAoIqijQIACKMAAAijwqjvDQBAGAUAQBgVRgEAEEYBAFBFtVEAAIRRAACEUWEUAABhFAAAVVQbBQBAGAUAQBgVRgEAEEYBABBGhVEAAIRRAABUUW0UAABhFAAAYVQYBQBAGAUAUEXRRgEAEEYBAIRRhFEAAIRRAABhFGEUAABhFABAFUUbBQAQRgEAEEYRRgEAhFEAAIRRhFEAAGEUAABVFG0UAEAYBQBAGEUYBQAQRgEAUEW1UQAAhFEAAIRRYRQAAGEUAABhVBgFAEAYBQBAFdVGAQAQRgEAEEaFUQAAhFEAAFRRbRQAAGEUAEAYRRgFAEAYBQAQRhFGAQAQRgEAVFG0UQAAhFEAAGEUYRQAAGEUAEAYRRgFABBGAQBQRdFGAQCEUQAAhFGEUQAAYRQAAFUUbRQAQBgFAEAYRRgFABBGAQAQRhFGAQCEUQAAVFFtFAAAYRQAAGFUGAUAQBgFAEAV1UYBABBGAQAQRoVRAACEUQAAYRRhFAAAYRQAQBVFGwUAQBgFABBGEUYBABBGAQCEUYRRAACEUQAAVRRtFAAAYRQAQBhFGAUAEEb9FQAAVFG0UQAAYRQAAGEUYRQAQBgFAEAYRRgFABBGAQBQRdFGAQCEUQAAhFGEUQAAYRQAAFUUbRQAQBgFAEAYFUYBABBGAQAQRoVRAACEUQAAVVQ91EYBABBGAQCEUYRRAACEUQAAYRRhFAAAYRQAQBVFGwUAQBgFABBGEUYBABBGAQBUUbRRAACEUQAAYRRhFAAAYRQAQBhFGAUAEEYBAFBF0UYBAIRRAACEUYRRAABhFAAAVRRtFABAGAUAQBhFGAUAEEYBABBGEUYBAIRRAABUUbRRAABhFAAAYRT/CwAACKMAAMIowigAAMIoAIAqijYKAIAwCgAgjCKMAgAgjAIAqKJoowAACKMAAMIowigAAMIoAIAwijAKAIAwCgCgiqKNAgAgjAIACKMIowAAwigAAKoo2igAgDAKAIAwijAKACCMAgAgjCKMAgAIowAAqKJoowAAwigAAMIowigAgDAKAIAwijAKACCMAgCooqCNAgAIowAAwigIowAAwigAgCqKNgoAgDAKACCMIowCACCMAgAIowijAAAIowAAqijaKAAAwigAgDCKMAoAgDAKAKCKoo0CACCMAgAIowijAADCKAAAwijCKACAMAoAgCqKNgoAIIwCACCMIowCAAijAAAIowijAADCKAAAqijaKACAMAoAIIyCMAoAIIwCAKiioI0CAAijAADCKAijAADCKACAMArCKACAMAoAoIqijQIAIIwCAAijCKMAAAijAACqKNooAADCKACAMIowCgCAMAoAIIwijAIAIIwCAKiiaKMAAMIoAADCKMIoAIAwCgCAMIowCgAgjAIAoIqijQIACKMAAAijCKMAAMIoAIAqCtooAIAwCgAgjIIwCgAgjAIACKMgjAIACKMAAKooaKMAAMIoAIAwCsIoAIAwCgCgioI2CgAgjAIACKMIo/6/AwAQRgEAhFGEUQAAhFEAAFUUbRQAAGEUAEAYRRgFAEAYBQAQRhFGAQCEUQAAVFG0UQAAYRQAAGEUYRQAQBgFAEAVRRsFABBGAQBQ5RBGAQCEUQAAYRSEUQAAYRQAQBUFbRQAQBgFABBGQRgFABBGAQBUUdBGAQCEUQAAYRSEUQAAYRQAQBgFYRQAQBgFAFBFQRsFABBGAQCEURBGAQCEUQAAYRRhFAAAYRQAQBVFGwUAQBgFABBGEUYBAIRRfwIAAFUUbRQAQBgFAEAYRRgFABBGAQAQRhFGAQCEUQAAVRS0UQAAYRQAQBgFYRQAQBgFAFBFQRsFABBGAQCEURBGAQCEUQAAYRSEUQAAYRQAQBUFbRQAQBgFABBGQRgFABBGAQCEURBGAQCEUQAAVRS0UQAAYRQAQBgFYRQAQBgFAFBF0UYBABBGAQCEUYRRAACEUQAAYRRhFABAGAUAQBVFGwUAEEYBAIRREEYBAIRRAABVFLRRAABhFABAGAVhFABAGAUAEEZBGAUAEEYBAFRR0EYBAIRRAABhFIRRAABhFABAGAVhFABAGAUAUEVBGwUAEEYBAIRREEYBAIRRAABVFLRRAABhFABAGAVhFABAGAUAEEZBGAUAEEYBAFRRtFEAAIRRAABhFGEUAEAYBQBQRUEbBQAQRgEAhFEQRgEAhFEAAGEUhFEAAGEUAEAVBW0UAEAYBQAQRkEYBQAQRgEAhFEQRgEAhFEAAFUUtFEAAGEUAEAYBWEUAEAYBQBQRUEbBQAQRgEAhFEQRgEAhFEAAGEUhFEAAGEUAEAVBW0UAEAYBQAQRkEYBQAQRgEAVFHQRgEAhFEAQBgFTAEAIIwCAAijIIwCAAijAACqKGijAADCKACAMArCKACAMAoAIIyCMAoAIIwCAKiioI0CAAijAADCKAijAADCKACAKgraKACAMAoAIIyCMAoAIIwCAAijIIwCAAijAACqKGijAADCKACAMArCKACAMAoAoIqCNgoAIIwCAAijIIwCAAijAADCKAijAADCKACgigLaKAAgjAIACKOAMAoACKMAAMIoCKMAAMIoAIAqCtooAIAwCgAgjIIwCgAgjAIAqKKgjQIACKMAAMIoCKMAAMIoAIAwCsIoAIAwCgCgioI2CgAgjAIACKMgjAIACKMAAKooaKMAAMIoAIAwCsIoAIAwCgAgjIIwCgDwX3+2bn/+GcYbFAAAAABJRU5ErkJggg==" artifact-kind=s.stdio.png artifact-ref="" }
 { id=plan path=plan.png hash="" width=1200 height=800 dpi=300 state=ready proxy-data-url="data:image/png;base64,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QkEoCAEQhIIQQBAKQkEIgCAUhACCUBAKQgAEoSAEEISCUBACIAgFIYAgFISCEABBKAgBBKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQACEIABKEgFIQAglAQAiAIBaEgBBCEghAAQSgIBSGAIBSEAAhCQSgIAQShIARAEApCQQggCAUhAIJQEPpTDiAIBSEAglAQAiAIBSEAglAQAiAIBSEAglAQAiAIBSGAIBSEghAAQSgIAQShIBSEAAhCQQggCAWhIARAEApCAEEoCAUhAIJQEAIIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEQhAAIQkEoCAEEoSAEQBAKQkEIIAgFIQCCUBAKQgBBKAgBEISCUBACCEJBCIAgFISCEEAQCkIABKEgFIQAglAQAiAIBSEAglAQAiAIBSEAglAQAiAIBSEAglAQAghCQSgIARCEghBAEApCQQiAIBSEAIJQEApCAAShIAQQhIJQEAIgCAUhgCAUhIIQAEEoCAEEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhAAIQgAEoSAUhACCUBACIAgFoSAEEISCEABBKAgFIYAgFIQACEJBKAgBBKEgBEAQCkJBCCAIBSEAgjAehGveEAAAwAoEoSAEAAAEoSAUhAAAgCAUhIIQAAAQhIJQEAIAAIJQEApCAABAEApCQQgAAAhCQSgIAQAAQSgIBSEAACAIBaEgBAAABKEgFIQAAIAgFISCEAAAEISCUBACAACCUBAKQgAAQBAKQkEIAAAIQkEoCAEAAEEoCAUhAAAgCAWhIAQAAAShIBSEAACAIBSEghAAABCEglAQAgAAglAQCkIAAEAQCkIAAABBKAgBAAAEoSAEAAAEoSAUhAAAgCAUhIIQAAAQhIJQEAIAAIJQEApCAABAEApCQQgAAAhCQSgIAQAAQSgIBSEAACAIBaEgBAAABKEgFIQAAIAgFISCEAAAEISCUBACAACCUBAKQgAAQBAKQkEIAAAIQkEoCAEAAEEoCAUhAAAgCAWhIAQAAAShIBSEAACAIBSEghAAABCEglAQAgAAglAQCkIAAEAQCkIAAABBKAgBAAAEoSAEAAAEoSAUhAAAgCAUhIIQAAAQhIJQEAIAAIJQEApCAABAEApCQQgAAAhCQSgIAQAAQSgIBSEAACAIBaEgBAAABKEgFIQAAIAgFISCEAAAEISCUBACAACCUBAKQgAAQBAKQkEIAAAIQkEoCAEAAEEoCAUhAAAgCAWhIAQAAAShIBSEAACAIBSEghAAABCEglAQAgAAglAQCkIAAEAQCkJBCAAACEJBCAAAIAgFIQAAgCAUhAAAgCAUhIIQAAAQhIJQEAIAAIJQEApCAABAEApCQQgAAAhCQSgIAQAAQSgIBSEAACAIBaEgBAAABKEgFIQAAIAgFISCEAAAEISCUBACAACCUBAKQgAAQBAKQkEIAAAIQkEoCAEAAEEoCAUhAAAgCAWhIAQAAAShIBSEAACAIBSEghAAABCEglAQAgAAglAQfnV6OQIAAJwlCAUhAAAgCAWhIAQAAAShIBSEAACAIBSEghAAABCEglAQ7t/j8+FSfjQAAAShIBSErQ5UhgAACEJBKAjrHagMAQAQhIJQEEpBWQgAgCAUhIKwnYKyEAAAQSgIBWG9BjUhAACCUBAKwmgKykIAAAShIBSE9RrUhAAACEJBKAi7NagJAQAQhIJQEHZrUBMCACAIBaEg7NagJgQAQBAKQkHYrUFNCACAIBSEgrBbg5oQAABBKAgFYbcGNSEAAIJQEArCbg1qQgAABKEgFISCEAAABKEgFISxGtSEANDkVEAQCkJBqAYNPQDoQAcDglAQCkJBaG4AQAe6HBCEglAQBmvQsgOAGnQ5IAgFoSAUhACAFHQ/IAgFoSCM1aBNBwA16IRAEApCQSgIAQCXiSsCQSgIBaEgBACcJQ4JBKEgFISFGjTlAOAscUggCAWhIBSEAICbxC2BIBSEglAQAgAOEucEglAQCsJCDRpxAHCTOCcQhIJQEApCAMBB4pxAEApCQSgIAQDXiIsCQSgIBaEgBABcIy4KBKEgFISCEABwijgqEISCUBAKQgDAHeKuQBAKQkEoCAEAd4i7AkEoCAWhIAQA3CHuCgShIBSEmhAACB8hHgtBKAgFoRoEAAQhCEJBKAitNgAgCEEQCkJBaLUBgMIF4skQhIJQEJpsAEAQgiAUhILQZAMAghAEoSA0xyYbABCEIAgFoTk22QCAIARBKAjNsckGAAQhCEJBaJHtNQAgCBGEglAQWmR7DQDs9fzwaghCQSgIjTUA4N8QgiAUhIOCcFITWhwAcHu4MRCEglAQCkIAwO3hxkAQCkJBKAgBALeHGwNBKAgF4ewmNDcA4PBwZiAIBaEgFIQAgMPDmYEgFISCMNOEtgYAXB0uDQShIBSEghAAcHg4MxCEglAQZprQ0ACAq8OlgSAUhILQf8IBADg5HBsIQkEoCAUhAODqcGkgCAWhIPRP7AAAJ4djA0EoCAWhgQYA3BvuDQShIBSEO99o4wIA7g33BoJQEArC4kZbFgBwb7g3EISCUBAWN9qsAIBjw8mBIBSEgrA40zYFABwbTg4EoSAUhMWZNigA4NhwdSAIBaEgLM60NQEAl4arA0EoCNnSJqPsZwcAZ4bDAwQhxbH2gwOAM8PhAYKQ3F77kQHAjaEGQRCSm2w/LAA4MNQgCEJaw+1nBAA2yUK/NghCNttuPxoAsFUT+pFBEAIAkMtCPywIQgAAik3oJwVBCABAqwz9gCAIAQBolaGfCwQhAAAAghAAAABBCAAAgCAEAABAEAIAACAIAQAAEIQAAAAIQgAAAAQhAAAAghAAAEAQAgAAIAgBAAAQhAAAAAhCAAAABCEAAACCEAAAAEEIAACAIAQAAEAQAgAAIAgBAAAQhAAAAAhCAAAABCEAAACCEAAAAEEIAACAIAQAAEAQAgAAIAgBAAAQhAAAAAhCAAAABCEAAACCEAAAAEEIAACAIAQAABCEAAAACEIAAAAEIQAAAIIQAAAAQQgAAIAgBAAAQBACAAAgCAEAABCEAAAACEIAAAAEIQAAAIIQAAAAQQgAAIAgBAAAQBACAAAgCAEAABCEAAAACEIAAAAEIQAAAIIQAAAAQQgAAIAgBAAAQBACAAAIQgAAAAQhAAAAghAAAABBCAAAgCAEAABAEAIAACAIAQAAEIQAAAAIQgAAAAQhAAAAghAAAABBCAAAgCAEAADgpv4CdnnizvlqynUAAAAASUVORK5CYII=" artifact-kind=s.stdio.png artifact-ref="" }
 { id=timber path=timber.png hash="" width=1200 height=800 dpi=300 state=ready proxy-data-url="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAABLAAAAMgCAIAAAC8ggxVAAA+KElEQVR42u3dsY3VYBCF0S2KEgi3AgpARIQUQQFbA0UQUxfZ6smB5Wf5n7lvfKRJyH5tcHQ/Gdi3v7+/uZ37+f7l8/78enc79/iz+vfx3e3c48/q48dXt3OPPysi8YpXvOIVr3jleHWtV29IAhawgGVg8YpXjle84hWveCUIHbCABSwDi1e8crziFa94xStB6IAFLGAZWLzileMVr3jFK14JQmABC1jAMrB4xSte8YpXvOIVrwQhsKgELGAZWLziFa8cr3jFK14JQmA5YAHLwOIVr3jleMUrXvFKEALLAQtYBhaveMUrxyte8YpXghBYwAIWsAwsXvGKV7ziFa94xStBCCxgOWAZWLziFa945XjFK14JQmABywHLwOIVr3jFK8crXvFKEAILWA5YBhaveMUrXvGKV7zilSAEFrCABSwDi1e84hWveAUlXvFKEAILWMByBhaveMUrXvHK8YpXghBYwAKWM7B4xSte8YpXjle8EoTAAhawnIHFK17xile84hWveCUIgQUsYAHLwOIVr3jFK17xyvFKEAILWMAysByveMUrXvGKV45XghBYwAKWgeV4xSte8YpXvHK8EoTAAhawDCzHK17xile84hWveCUIgQUsYBlYvOIVr3jFK17xildOEAILWMAysHjleMUrXvGKV7xyghBYwAKWgcUrxyte8YpXvOKVE4TAAhawDCxe8YpXvOIVr3jFK14JQmABC1gGFq94BSVe8YpXvOKVIHTAAhawDCxe8crxile84hWvBKEDFrCAZWDxileOV7ziFa94JQgdsIAFLAOLV7ziFa94xSte8UoQAgtYwAKWgcUrXvHK8YpXvOKVIASWAxawDCxe8YpXjle84hWvBCGwHLCAZWDxile8crziFa94JQiB5YAFLAOLV7ziFa94xSte8UoQAgtYwAKWgcUrXvGKV45XvOKVIAQWsBywDCxe8YpXvHK84hWvBCGwgOWAZWDxile84pXjFa94JQiBBSxgAcvA4hWveMUrXvGKV7wShMACFrCoZGDxile84hWvHK94JQiBBSxgOQOLV7ziFa945XjFK0EILGAByxlYvOIVr3jFK8crXglCYAELWMAysHjFK17xile84hWvBCGwgAUsA8vxile84hWveOV4JQiBBSxgGViOV7ziFa94xSvHK0EILGABy8ByvOIVr3jFK17xileCEFjAApaBxSte8YpXvOIVr3hFJEEILGABy8DileMVr3jFK17xyglCYAELWAYWrxyveMUrXvGKV04QAgtYwDKweOV4xSte8YpXvOKVIAQWsIBlYPGKV7ziFa94xSteCUIqAQtYwDKweMUrxyte8YpXvBKEDljAApaBxSteOV7xile84pUgdMACFrAMLF7xyvGKV7ziFa8EYaEImwMWsIDlDCxe8YpXvOIVr3jFq7FBuFODIaQCC1jAMrAMLF7xile84hWveCUIG1IwQVVgAQtYBpaBxSte8YpXvOIVrwRhZxA2wgosYAHLwDKweMUrXvGKV7zilSDsrEFBCCxgAcvA4hWveMUrXvHK8WpCEJ6owUZbgQUsYBlYBhaveMUrXvGKV7wShIIQWMACloFlYPGKV45XvOIVrwShIHTAApaBZWDxileOV7ziFa8EoSB0wAKWgWVg8YpXjle84hWvBOHyIGzhFVjAApaBZWDxile84hWveMUrQegLIbCABSwDy8DiFa8cr3jFK14JQkHogAUsA8vA4hWvHK94xSteCUJB6IAFLAPLwOIVrxyveMUrXglCQQgsYAHLwDKweMUrXvGKV7zilSBc0ITAAhawgGVC8YpXvOIVr3jleDUhCE80IbCABSxgmVC84hWveMUrXjle3TEIgQUsYAHLwOIVr3jFK17xyvFqThAez0JgAQtYwDKweMUrXvGKV7wiEq8GBuF+EwILWMByBhaveMUrXvGKV7zi1eQgBBawgOUMLF7xile84pXjFa8EIbCABSxnYPGKV7ziFa8cr3glCIEFLGA5A4tXvOIVr3jFK169plc7/yxOEAILWM7AMrB4xSte8YpXvOLVWK+O/MeZghBYwAKWgWVg8YpXvOIVr3jFq1FePfWr9QQhsIAFLAPLwOIVr3jFK15BiVc3DcKQdwpCYAHLwDKweMUrxyte8YpXvKquQUEILGABy8AysHjFK17xildQ4tUEr07UYEi7CkJgAcvAMrB4xSvHK17xile8EoQOWMAysAwsXvHK8YpXvOIVrwShAxawDCwDi1e8crziFa94xStBCCxgAcvAMrB4xSte8YpXvOIVr5YEYftrBSGwgGVgGVi84pXjFa94xSte+ULogAUsA8vA4hWvHK94xSte8UoQOmABy8AysHjFK8crXvGKV7wShMACFrAMLAOLV7ziFa94xSte8UoQAotKwDKwDCxe8YpXjle84hWvLmrCBK8EIbCAZWAZWLzileMVr3jFK141NKEgBBawgGVgGVi84hWveMUrx6s7BmGIV4IQWMAysAwsXvHK8YpXvOIVr0qzMOeFghBYwDKwDCxe8crxile84hWvipowzStBCCxgGVgGFq945XjFK17xilc39UoQAgtYwDKweMUrxyte8YpXvBKEDljAApaBxSteOV7xile84pUgdMACFrAMLF7xyvGKV7ziFa8EIbCABSxgGVi84hWveMUrXvGKV4IQWFQCFrAMLF7xileOV7ziFa8EIbAcsIBlYPGKV7xyvOIVr3glCIHlgAUsA4tXvOKV4xWveMUrQQgsYAELWAYWr3jFK17xile84pUgBBawHLAMLF7xile8crziFa8EIbCA5YBlYPGKV7zileMVr3glCIEFLAcsA4tXvOIVr3jFK17xShACC1jAApaBxSte8YpXvCISr3glCIEFLGA5A4tXvOIVr3jleMUrQQgsYAHLGVi84hWveMUrxyteCUJgAQtYzsDiFa94xSte8YpXvBKEwAIWsIBlYPGKV7ziFa94BSVeCUJgAQtYBpbjFa94xSte8crxShACC1jAMrAcr3jFK17xileOV4IQWMACloHleMUrXvGKV7ziFa8EIbCABSwDi1e84hWveMUrXvHKCUJgAQtYBhavHK94xSte8YpXThACC1jAMrB45XjFK17xile8coIQWMACloHFK17xile84hWveMUrQQgsYAHLwOIVr4jEK17xile8EoQOWMACloHFK145XvGKV7zilSB0wAIWsAwsXvHK8YpXvOIVrwShAxawgGVg8YpXvOIVr3jFK14JQmABC1jAMrB4xSteQYlXvOIVr8YF4eMf3P4hCVjAMrAMLF7xyvGKV7zilSAUhA5YwDKwDCxe8crxile84pUgFIQOWMAysAwsXvHK8YpXvOKVIBSEwAIWsAwsA4tXvOIVr3jFK14JQkEILCoBy8AysHjFK145XvGKV4JQEALLAcvAMrB4xSteOV7xild+7QSwgOWAZWDxile84pXjFa94JQiBBSxgAcvA4hWveMUrXvGKV7wShMACFrCcgcUrXvGKV7xyvOKVIAQWsIDlDCxe8YpXvOKV4xWvBCGwgAUsZ2Dxile84hWvSkEI/A8FecUrQQgsAwtYwDKweMUrXvGKV9U1GPhCIvFKEBpYBhawDCzHK17xile8KkrBBFR5xStBCCwDC1jAMrB4xSte8YpXnUEY8k4i8UoQGlgGFrAMLMcrXvGKV7yqrkFByCtBCCwDC1jAMrB4xSteQYlXE7w6UYMh7UokXglCA8vAApaB5XjFK17xileC0PFKEBpYBhawDCzHK17xile8EoSOV4LQwDKwgGVgOV7xile84pUg5BWvBKGBZWABy8DiFa94xSte8WpJELa/lki8EoQGloEFLAPL8YpXvOIVr3whdLwShAaWgQUsA8vxile84hWvBKHjlSA0sAwsYBlYjle84hWveCUIecUrQWhgGVjAMrB4xSte8YpXvBKEvIKSIDSwgAUsA4tXjle84hWvLmpCXvFKEALLwAIWsAwsXvGKV45XQ7wShLzilSA0sIAFLAOLV7ziFa94JQhza5BXvBKEwDKwgAUsA4tXvOIVr3jVmYW84pUgBJaBBSxgGVi84hWveMWrmV7FpiCveCUIgWVgAcsZWLziFa94xSte8YpXghBYwAIWsAwsXvGKV7ziFa8crwQhsIA1DCx3/IjEK14ZWIKQV7xyvBKEwAKWIBSEjle8MrAEIa945XglCIEFLEEoCB2veGVgCUJe8crxShACC1iCUBDyile8MrAEIa94xSteCUJgAUsQCkJeQYlXBpYg5BWveOUEIbCAJQgFIa8crwwsQcgrXvHKCUJgAQtYBhavHK94xSte8YpXThACC1jAMrB4xSte8YpXvOIVr3glCIEFLGAZWLzileMVr3jFK14JQgcsYAHLwOIVrxyveMUrXvFKEDpgAQtYBhaveOV4xSte8YpXghBYwAIWsAwsXvGKV7ziFa94xStBCCwkAQtYBhaveMUrxyte8YpXghBYDljAMrB4xSteOV7xile8EoTAcsACloHFK17xyvGKV7zilSAEFrCABSwDi1e84hWveMUrXvFKEAILWFQCloHFK17xileOV7zilSAEFrAcsAwsXvGKV7xyvOIVrwQhsIDlgGVg8YpXvOKV4xWveCUIgQUsYAHLwOIVr3jFK17xile8EoTAAhawnIHFK17xile8crzilSAEFrCA5QwsXvGKV7zileMVrwQhsIAFLGdg8YpXvOIVr3jFK14JQmABC1jAMrB4xSte8YpXvIISrwQhsIAFLAPL8YpXvOIVr3jleCUIgQUsYBlYjle84hWveMUrxytBCCxgAcvAcrziFa94xSte8YpXghBYwAKWgcUrXvGKV7ziFa945QQhsIAFLAOLV45XvOIVr3jFKycIgQUsYBlYvHK84hWveMUrXjlBCCxgAcvA4pXjFa94xSte8YpXghBYwAKWgcUrXrknjki84pV9ZV8JQmA5YAHLwOKVIBSEjle8sq/sK0EILAcsYBlYvBKEgtDxilf2lX0lCIHlgAUsA4tXglAQ8opXvLKv7CtBCCxgAQtYBhavBKEg5BWUeGVf2VeCEFjAcsAysHglCAUhrxyv7Cv7ShACC1gOWAYWr3jFqwtBCIxVXvGKV7wShMACFrCAZWDxile8qq7BwBcSiVe8sq8EIbCA5YBlYPGKV7wqSsEEVHnFK17xShACC1jAApaBxSte8aozCEPeSSRe8cq+EoTAApYDloHFK17xqroGBSGveMUr+0oQAgtYwBKEvIISryZ49Vr/ISqveMUr+0oQAgtYwAKWgcUrXvFKEPKKV7yyrwQhsIDlgGVg8YpXvBKEjle8sq8EIbCA5YBlYPGKV7wShI5XvLKvBCGwgOWAZWDxile8Wh6E7a8lEq94ZV8JQmABywHLwOIVr3jlC6HjFa/sK0EILGA5YBlYvOIVrwSh4xWv7CtBCCxgOWAZWLziFa8EIa94xSv7ShACC1jAApaBxSte8UoQ8gpKvLKvBCGwgAUsZ2Dxile8uqgJecUrXvHKghKEwAIWsAQhrxyvhnglCHnFK17ZV4IQWMACFrAMLF7xShDm1iCveMUrXglCYAELWMAysHjFK151ZiGveMUrXtlXghBYwAKWIOQVr3g106vYFOQVr3jFK0EILAcsYBlYvOIVr3jFK17xileCEFjAAhawDCxe8YpXvHK84hWvBCGwgOWAZWDxile84pXjFa94JQiBBSwHLAOLV7ziFa8cr3jFK0EILGABC1gGFq94xSte8YpXvOKVIAQWsICFJAOLV7ziFa945XjFK0EILGAByxlYvOIVr3h1O6/c8SMSrwShgWVgAcvAcrziFa94JQgFoeOVIDSwDCxgGViOV7ziFa8EoSB0vBKEBpaBBSwDy/GKV7zilSAUhLzilSA0sAwsYBlYvOIVr3jFK0EoCHkFJUFoYBlYwDKweOV4xSteCUJByCsnCA0sAwtYBhavHK94xSte8YpXThACC1jAMrB45XjFK17xile84pUgBBawgGVg8YpXvOIVr3jFK14JQgcsYAHLwOIVrxyveMUrXvFKEDpgAQtYBhaveOV4xSte8YpXgtABC1jAMrB4xSte8YpXvOIVrwQhsIAFLGAZWLziFa+IxCte8YpXghBYDljAMrB4xSteOV7xile8EoTAcsACloHFK17xyvGKV7zilSAElgMWsAwsXvGKV7ziFa94xStBCCxgAQtYBhaveMUrXkGJV7zilSAEFrAcsAwsXvGKV7xyvOIVrwQhsIDlgGVg8YpXvOKV4xWveCUIgQUsBywDi1e84hWveMUrXvFKEAILWMACloHFK17xile8crzilSAEFrCA5QwsXvGKV7zileMVrwQhsIAFLGdg8YpXvOIVrxyveCUIgQUsYAHLwOIVr3jFK17xile8EoTAAhawgEUkXvGKV7ziFa8crwQhsIAFLAPL8YpXvOIVr3jleCUIgQUsYBlYjle84hWveMUrxytBCCxgAcvA4hWveMUrXvGKV7zilSAEFrCAZWDxCkq84hWveMUrXjlBCCxgAcvA4pXjFa94xSte8coJQmABC1gGFq8cr3jFK17xildOEAILWMAysHjFK17xile84hWveCUIgQUsYBlYvOKV4xWveMUrXglCByxgAcvA4tUKEDbHK17xytlXvOKVIAQWsIAFLANrrFc7NRj4QiLxilf2lX3FK0HogAUsYBlYvCpKwQRUecUrXvHKvuIVrwQhsIAFLAOLV51BGPJOIvGKV/aVfcUrQeiABSxgGVi8qq5BQcgrXvHKvuIVrwQhsIAFLCoZWBO8OlGDIe1KJF7xyr6yr3glCB2wgAUsA4tXgtDxilf2lX3FK0HogAUsYBlYvBKEjle8sq/sK14JQgcsYAHLwOKVIOQVr3hlX9lXvBKEwAIWsIBlYPFqSRC2v5ZIvOKVfWVf8UoQOmABC1gGFq98IXS84pV9ZV/xShA6YAELWAYWrwSh4xWv7Cv7ileC0AELWMAysHglCHnFK17ZV/YVrwQhsIAFLGAZWLwShLyCEq/sK17xShACywELWAYWry5qQl7xile8sqB4xStBCCxgAcsZWEO8EoS84hWv7Cte8UoQAgtYwAKWgSUIc2uQV7ziFa/sK17xShACC1jAMrB41ZmFvOIVr3hlX/GKV4IQWMACFrAMrJlexaYgr3jFK17ZV7xyghBYwAKWgcUrXvGKV7ziFa94xStBCCxgAcvA4hWvHK94xSte8UoQOmABC1gGFq945XjFK17xileC0AELWMAysHjFK8crXvGKV7wShMACFrCAZWDxile84hWveMUrXglCYCEJWMAysHjFK145XvGKV7wShMBywAKWgcUrXvHK8YpXvOKVIASWAxawDCxe8YpXjle84hWvBCGwgAUsYBlYvOIVr3jFK17xileCEFjAohKwDCxe8YpXvHK84hWvBCGwgOWAZWDxile84pXjFa94JQiBBSwHLAOLV7ziFa8cr3jFK0EILGABC1gGFq94xSte8YpXvOKVIAQWsIDlDCxe8YpXvOKV4xWvBCGwgAUsZ2Dxile84hWvHK94JQiBBSxgOQOLV7ziFa94xSte8UoQAgtYwAKWgcUrXvGKV7ziFZR4JQiBBSxgGViOV7ziFa94xSvHK0EILGABy8ByvOIVr3jFK145XglCYAELWAaW4xWveMUrXvGKV7wShMACFrAMLF7xile84hWveMUrJwiBBSxgGVi8crziFa94xSteOUEILGABy8DileMVr3jFK17xyglCYAELWAYWrxyveMUrXvGKV7wShMACFrAMLF7xile84hWveMUrQeiABSxgGVi84pXjFa94xSteCUIHLGABy8DiFa8cr3jFK17xShA6YAELWAYWr3jFK17xile84pUgBBawgAUsA4tXvOIVlHjFK17xShACywELWAYWr3jFK8crXvGKV4IQWA5YwDKweMUrXjle8YpXvBKEwHLAApaBxSte8YpXvOIVr3glCIEFLGABy8DiFa94xSvHK17xShACC1gOWAYWr3jFK145XvGKV4IQWMBywDKweMUrXvHK8YpXvBKEwAKWA5aBxSte8YpXvOIVr3glCIEFLGABy8DiFa94xSteOV7xShACC1jAcgYWr3jFK17xyvGKV4IQWMACljOweMUrXvGKV45XvBKEwAIWsEpF2JyBxSteOQOLV7ziFa8EIbCABayxYO3UYOALicQrXhlYgpBXvHK8EoTAAhawilIwQVUDi1e84pUg5BWveMUrQQgsYAGrMwhD3kkkXvHKwBKEvOKV45UgBBawgFVdg4KQV7zilYHFK17xileCEFhUAtYEsE7UYEi7EolXvDKwBCGveOV4JQiBBSxgCULHK14ZWIKQV7xyvBKEwAIWsASh4xWvDCxByCteOV4JQmABC1iCkFe84pWBJQh5xSte8UoQAgtYwFoShO2vJRKveGVgCUJe8crxShACC1jA8oXQ8YpXBpYg5BWvHK8EIbCABSxB6HjFKwNLEPKKV45XghBYwAKWIOQVr3hlYAlCXvGKV7wShKvAcscPSYLQwDKwDCxeCULHK17xShAKQkHoEsF6lRo0sAwsA4tXgpBXvOIVrwShIBSEwOpvQgPLwDKweGVC8YpXvOKVIBSEThDeMQgNLAPLwOKVgcUrXvGKV4JQEDpBOA2s8Bo0sAwsA4tXgpBXvOIVrwShIBSEwOppQgPLwDKwnIHFK17xileCEFjAAhawDCxe8YpXvOIVr3jFK0EILAcsYBlYvOIVrxyveMUrXglCYDlgAcvA4hWveOV4xSte8UoQAssBC1gGFq94xSte8YpXvOKVIAQWsIAFLAOLV7ziFa+gxCte8UoQAgtYDlgGFq94xSteOV7xileCEFjAcsAysHjFK17xyvGKV7wShMAClgOWgcUrXvGKV7ziFa94JQiBBSxgAcvA4hWveMUrXjle8UoQAgtYwHIGFq94xSte8crxileCEFjAApYzsHjFK17xileOV7wShMACFrCcgcUrXvGKV7ziFa94JQiBBSxgAcvA4hWveMUrXvHK8UoQAgtYwDKwHK94xSte8YpXjleCEFjAApaB5XjFK17xile8crwShMACFrAMLF7xile84hWveMUrXglCYAELWAYWr6DEK17xile84pUThMACFrAMLF45XvGKV7ziFa+cIAQWsIBlYPHK8YpXvOIVr3jlBCGwgAUsA4tXvOIVr3jFK17xileCEFjAApaBxSteOV7xile84pUgdMACFrAMLF7xyvGKV7ziFa8EoQMWsIBlYPGKV45XvOIVr3glCB2wgAUsA4tXvOIVr3jFK17xShACC1jAApaBxSte8crxile84pUgBJYDFrA6wHLHj0i84pUgtK94xSsnCIEFLGAJQkHoeMUrQWhf8YpXThACC1jAEoSC0PGKV4LQvuIVr5wgBBawgCUIBSGveMUrQWhf8YpXvBKEwAIWsAShIOQVlHglCO0rXvFKEDpgAQtYglAQ8srxShDaV7zilSB0wAIWsAwsXvHK8YpXvOIVrwShAxawgGVg8YpXvOIVr3jFK14JQmABC1jAMrB4xSteOV7xile8EoTAcsACloHFK17xyvGKV7zilSAElgMWsAwsXvGKV45XvOIVrwQhsIAFLGAZWLziFa94xSte8YpXghBYwEISsAwsXvGKV7xyvOIVrwQhsIDlgGVg8YpXvOKV4xWveCUIgXWpCIG/hBpYwDKweGVg8YpXvOIVr3glCIFVXYOBL0QSsAwsA8vA4hWvHK94xStBCKyiFExQFVjAMrB4ZWDxile84hWveCUIgdUZhCHvRBKwDCwDy8DiFa8cr3jFK0EIrOoaFITAMrB4ZWDxile84hWveOUE4QSwTtRgSLsiCVgGloFlYPGKV45XvOKVIASWIHTAMrAMLAOLV7xyvOIVrwQhsAShA5aBZWAZWLzileMVr3glCIElCIEFLAPLwDKweMUrXvGKV7wShMBaEoTtr0USsAwsA8vA4hWvHK94xStBCCxfCB2wDCwDy8DiFa8cr3jFK0EILEHogGVgGVgGFq945XjFK14JQmAJQmABy8AysAwsXvGKV7ziFa8EIbAEIbCoZGAZWLziFa945XjFK0EIrIuaEFjAMrB4ZULxile84hWveOUE4RCwBCGwgGVgGVi84hWveMUrIvFKEArC3BoEFrAMLF4ZWLziFa94xSteCUJgdWYhsIBlYPHKwOLVOq/c8SMSr3hlXwlCYJU2IbCAJQidgcUrQSgIecUrXtlXghBYwAKWIOQVr3glCAUhr3hlXzlBCCxgAUsQ8srxShAKQl7xyr5yghBYwAKWIOSV45UgFIS84pV95QQhsIAFLEHIK17xShAKQl7xyr6yrwQhsIAFLEHIK15BiVe84hWveCUIHbCABSwDi1e8crziFa94xStB6IAFLGAZWLzileMVr3jFK14JQgcsYAHLwOIVr3jFK17xile8EoTAAhawgGVg8YpXvHK84hWveCUIgeWABSwDi1e84pXjFa94xStBCCwHLGAZWLziFa8cr3jFK14JQmA5YAHLwOIVr3jFK17xile8EoTAAhawgGVg8YpXvOKV4xWveCUIgQUsBywDi1e84hWvHK94xStBCCxgOWAZWLziFa945XjFK14JQmABC1jAMrB4xSte8YpXvOIVrwQhsIAFLCoZWLziFa94xSvHK14JQmABC1jOwOIVr3jFK145XvFKEAILWMByBhaveMUrXvHK8YpXghBYwAIWsAwsXvGKV7ziFa94xStBCCxgAcvAcrziFa94xSteOV4JQmABC1gGluMVr3jFK17xyvFKEAILWMAysByveMUrXvGKV7zilSAEFrCAZWDxile84hWveMUrXhFJEAILWMAysHjleMUrXvGKV7xyghBYwAKWgcUrxyte8YpXvOKVE4TAAhawDCxeOV7xile84hWveCUIgQUsYBlYvOIVr3jFK17xileCkErAAhawDCxe8crxile84hWvBKEDFrCAZWDxileOV7ziVaZX7vgRSRACy8AysAwsXjle8YpXvBKEgtAJQmAZWAaWgcUrxyte8YpXglAQOkEILAPLwDKweOV4xSte8UoQCkJeCUJgGVgGloHFK17xile84pUgFISCkErAMrAMLAOLV7xyvOIVrwShIBSEDlgGloFlYPGKV45XvOIVr3glCB2wgAUsA4tXvHK84hWveMUrQQgsYAELWAYWr3jFK17xile84pUgBJYDFrAMLF7xileOV7ziFa8EIbAcsIBlYPGKV7xyvOIVr3glCIHlgAUsA4tXvOIVr3jFK17xShACC1jAApaBxSte8YpXROIVr3glCIEFLAcsA4tXvOIVrxyveMUrQQgsYDlgGVi84hWveOV4xSteCUJgAcsBy8DiFa94xSte8YpXvBKEwAIWsIBlYPGKV7ziFa+gxCteCUJgAQtYzsDiFa94xSteOV7xShACC1jAcgYWr3jFK17xyvGKV4IQWMACljOweMUrXvGKV7ziFa8EIbCABSxgGVi84hWveMUrXjleCUJgAQtYBpbjFa94xSte8crxShACC1jAMrAcr3jFK17xileOV4IQWMACloHFK17xile84hWveMUrQQgsYAHLwOIVkXjFK17xile8coIQWMACloHFK8crXvGKV7zilROEwAIWsAwsXjle8YpXvOIVr5wgBBawgGVg8YpXvOIVr3jFK17xShACC1jAMrB4xSso8YpXvOIVrwShAxawgGVg8YpXjle84hWveCUIHbCABSwDi1e8crziFa94xStB6IAFLGAZWLziFa94xSte8WoLwuZ4JQiB5QwsYBlYvOIVr3jFK16N9WqnBgNfSCRBCCwDy8AysHjleMUrXvGKV0UpmIAqrwQhsIBlYBlYvOIVr3jFK17xqjMIQ95JJEEILAPLwDKweOV4xSte8YpX1TUoCAUhsIBlYAHLwOIVr3jFKyjxaoJXJ2owpF2JJAiBZWAZWAYWrxyveMUrXvFKEDpBCCwDy8AysHjleMUrXvGKV4LQCUJgGVgGloHFK8crXvGKV7wShLwShMAysAwsA4tXvOIVr3jFK14tCcL21xJJEALLwDKwDCxeOV7xile84pUvhE4QAsvAMrAMLF45XvGKV7zilSB0ghBYBpaBZWDxyvGKV7ziFa8EIa8EIbAMLAPLwOIVr3jFK17xileCUBBSCVgGFrAMLF7xyvGKV7zi1UVNyCtBCCxgGVjAMrB4xSte8crxaohXglAQAgtYBhawDCxe8YpXvOIVrwRhbg3yShACC1gGloHFK17xile84hWvOrOQV4IQWMAysIBlYPGKV7ziFa94NdOr2BTklSAEFrAMLAPL8YpXvOIVr3jFK14JQmABC1gGFq94xSte8YpXvOKVE4TAAhawDCxeOV7xile84hWvnCAEFrCAZWDxyvGKV7ziFa945QQhsIAFLAOLV7ziFa94xSte8YpXghBYwAKWgcUrXhGJV7ziFa94JQgdsIAFLAOLV7xyvOIVr3jFK0HogAUsYBlYvOKV4xWveMUrXglCByxgAcvA4hWveMUrXvGKV7wShMACFrCAZWDxile8ghKveMUrXglCYDlgAcvA4hWveOV4xSte8UoQAssBC1gGFq94xSvHK17xileCEFgOWMAysHjFK17xile84hWvBCGwgAUsYBlYvOIVr3jleMUrXglCYAHLAcvA4hWveMUrxyte8UoQAgtYDlgGFq94xSteOV7xileCEFjAAhawDCxe8YpXvOIVr3jFK0EILGABC0kGFq94xSte8crxileCEFjAApYzsHjFK17xileOV7wShMACFrCcgcUrXvGKV7xyvOKVIAQWsIAFLAOLV7ziFa94xSte8UoQAgtYwDKwoMQrXvGKV7zileOVIAQWsIBlYDle8YpXvOIVrxyvBCGwgAUsA8vxile84hWveOV4JQiBBSxgGVi84hWveMUrXvGKV7wShMACFrAMLF45XvGKV7ziFa+cIAQWsIBlYPHK8YpXvOIVr3jlBCGwgAUsA4tXjle84hWveMUrXglCYAELWAYWr3jFK17xile84pUgRBKwgAUsA4tXvHK84hWveMUrQeiABSxgGVi84pXjFa94xSteCUIHLGABy8DiFa8cr3jFK17xShACC1jAApaBxSte8YpXvOIVr3glCIFFJWABy8DiFa945XjFK17xShACywELWAYWr3jFK8crXvGKV4IQWA5YwDKweMUrXjle8YpXvBKEwAIWsIBlYPGKV7ziFa94xSteCUJgAcsBy8DiFa94xSvHK17xShACC1gOWAYWr3jFK145XvGKV4IQWMBywDKweMUrXvGqFITN8YpXvHKCEFjAApaBxSte8YpXY73aqcHAFxKJV7wShAYWsIDlBCGveMUrXhWlYAKqvOIVrwShgQUsYAFLEPKKV7ziVWcQhryTSLzilSA0sIAFLCcIecUrXvGqugYFIa94xStBCCxgAcvA4hWvoMSrCV6dqMGQdiUSr3glCA0sYAHLCUJe8YpXvBKEjle8EoQGFrCA5QQhr3jFK14JQscrXglCAwtYwHKCkFe84hWvBCGveMUrQWhgAQtYwBKEvOIVr3i1JAjbX0skXvFKEBpYwAKWE4S84hWveOULoeMVrwShgQUsYDlByCte8YpXgtDxileC0MACFrCcIOQVr3jFK0HIK17xShAaWMACFrAEIa94xSteCUJeQYlXghBYwAKWgeV4xSte8eqiJuQVr3jFK0EIrCVgueOHJEHIKwPLwOJVVxPyile84pUgBJYgFIQGFq8MLGdg3TEIecUrXvFKEAJLEApCA4tXBpYVZWBN8yq8BnnFK14JQgNLEDpgCUJeGVgGFq96mpBXvOKVE4TAEoSC0MDiFa8MLAOLV7ziFa94JQiBJQgFoYHFKwPLGVi84hWveCUIHbCABSwDi1e8crziFa94xStB6IAFLGAZWLzileMVr3jFK14JQmABC1jAMrB4xSte8YpXvOIVrwQhsJAELGAZWLziFa8cr3jFK14JQmA5YAHLwOIVr3jleMUrXvFKEALLAQtYBhaveMUrxyte8YpXghBYwAIWsAwsXvGKV7ziFa94xStBCCxgUQlYBhaveMUrXjle8YpXghBYwHLAMrB4xSte8crxile8EoTAApYDloHFK17xileOV7zilSAEFrCABSwDi1e84hWveMUrXvFKEAILWMByBhaveMUrXvHK8YpXghBYwAKWM7B4xSte8YpXjle8EoTAAhawnIHFK17xile84hWveCUIgQUsYAHLwOIVr3jFK17xCkq8EoTAAhawDCzHK17xile84pXjlSAEFrCAZWA5XvGKV7ziFa8crwQhsIAFLAPL8YpXvOIVr3jFK14JQmABC1gGFq94xSte8YpXvOKVE4TAAhawDCxeOV7xile84hWvnCAEFrCAZWDxyvGKV7ziFa945QQhsIAFLAOLV45XvOIVr3jFK14JQmABC1gGFq94xSte8YpXvOKVIHTAAhawDCxe8crxile84hWvBKEDFrCAZWDxileOV7ziFa94JQgdsIAFLAPrVb1yx49IvOKVfWVf8UoQOmABC1gGliAUhI5XvLKv7CteCUIHLGABy8AShILQ8YpX9pV9xStB6IAFLGAZWIJQEPKKV7yyr+wrXglCYAELWMAysAShIOQVlHhlX9lXvBKEwHLAApaBJQgFIa8cr+wr+4pXghBYDljAMrB4xSteOV7xile8EoTAcsACloHFK17xile84hWveCUIgQUsYAHLwOIVr3jFK8crXvFKEAILWA5YBhaveMUrXjle8YpXghBYwHLAMrB4xSte8crxile8EoTAAhawgGVg8YpXvOIVr3jFK14JQmABC1hIMrB4dXOvwn8lBq94xSte2VeCEFjAAhawDCxe8aq6BgNfSCRe8cq+sq8EIbAcsIBlYPGKV0UpmIAqr3jFK17ZV4IQWMACFrAMLF7xqjMIQ95JJF7xyr6yrwQhsBywgGVg8YpX1TUoCHnFK17ZV7wShMACFrAMLCjxaoJXJ2owpF2JxCte2Vf2lSAElgMWsAwsXvFKEDpe8cq+sq8EIbAcsIBlYPGKV4LQ8YpX9pV9JQiB5YAFLAOLV7wShLziFa/sK/tKEAILWMACloHFK14tCcL21xKJV7yyr+wrQQgsByxgGVi84pUvhI5XvLKv7CtBCCwHLGAZWLzilSB0vOKVfWVfCUJgOWABy8DiFa8EIa94xSv7yr4ShMACFrCAZWDxileCkFdQ4pV9xStBCCxgOWAZWLzi1UVNyCte8YpXFhSvBCGwgAUsA8vxaohXgpBXvOKVfcUrQQgsYAELWAYWrwRhbg3yile84pV9JQiBBSxgAcvA4hWvOrOQV7ziFa/sK14JQmABC1jAMrB4NdOr2BTkFa94xSv7ShA6YAELWAYWr3jFK1497ZU7fkTiFa8EoYEFLGA5QcgrXvFKEApCxyteCUIDC1jAcoKQV7zilSAUhI5XvBKEBhawgOUEIa94xStBKAh5xSteCUIDC1jAApYg5BWveCUIBSGvoMQrQWhgAQtYgtDxile8EoSCkFeOV4LQwAIWsASh4xWveMUrXvHK8UoQAgtYwDKwHK94xSte8YpXvOKVIAQWsIBlYPGKV7ziFa94xSteOUEILGABy8DileMVr3jFK17xyglCYAELWAYWrxyveMUrXvGKV04QAgtYwDKweMUrXvGKV7ziFa94JQiBBSxgGVi84hWReMUrXvGKV4LQAQtYwDKweMUrxyte8YpXvBKEDljAApaBxSteOV7xile84pUgdMACFrAMLF7xile84hWveMUrQQgsYAELWAYWr3jFKyjxile84pUgBJYDFrAMLF7xileOV7ziFa8EIbAcsIBlYPGKV7xyvOIVr3glCIHlgAUsA4tXvOIVr3jFK17xShACC1jAApaBxSte8YpXjle84pUgBBawHLAMLF7xile8crziFa8EIbCA5YBlYPGKV7zileMVr3glCIEFLGABy8DiFa94xSte8YpXvBKEwAIWsJBkYPGKV7ziFa8cr3glCIEFLGA5A4tXvOIVr3jleMUrQQgsYAHLGVi84hWveMUrxyteCUJgAQtYwDKweMUrXvGKV7ziFa8EIbCABSwDC0q84hWveMUrXjleCUJgAQtYBpbjFa94xSte8crxShACC1jAMrAcr3jFK17xileOV4IQWMACloHFK17xile84hWveOWeOEEILGAZWAYWr3jleMUrXvFKEApCByxgGVgGFq945XjFK17xShAKQgcsYBlYBhaveOV4xSte8UoQCkJgAQtYBpaBxSte8YpXvOIVrwShIAQWlYBlYBlYvOIVrxyveMUrQSgIgeWAZWAZWLziFa8cr3jFK175tRPAcsACloHFK17xyvGKV7zilSAEFrCABazRA2vnr1vwile8coKQV7zilSAEFrCABayxA+vI38LnFa94xStByCte8UoQAgtYwALWqIH11L/M5hWveMUrQcgrXvFKEAILWFQC1k2DMOSdROIVrwShfcUrXjlBCCxgAcvAqq5BQcgrXvFKEPKKV7wShMACFpWANWFgnf6VPrziFa945XjFK14JQmABywFLEPKKV7zileMVr3glCIEFLAcsQcgrXvGKV45XvOKVIAQWsBywBCGveMUrXtlXvOIVrwQhsIAFLGDNDML21xKJV7wShPYVr3jlBCGwgAUsA8sXQscrXglC+4pXvHKCEFjAApaBJQgdr3glCO0rXvHKCUJgAQtYBpYg5BWveCUI7Ste8YpXghBYwAKWgSUIeQUlXglCXvGKV4LQAQtYwDKwLmpCXvGKV7yyoHjFK14JQmABywFryMAShLziFa8EIa94xStBCCxgAQtYgjC3BnnFK17xyr7iFa94JQiBBSxgGVidWcgrXvGKV4KQV7zilSAEFrCABayZAys2BXnFK17xyr7ileOVIAQWsIBlYPGKV7ziFa94xSte8UoQAgtYwDKweOV4xSte8YpXvHKCEFjAApaBxSvHK17xile84pUThMACFrAMLF45XvGKV7ziFa94JQiBBSxgGVi84hWveMUrXvGKV4IQScACFrAMLF7xyvGKV7ziFa8EoQMWsIBlYPGKV45XvOIVr3glCB2wgAUsA4tXvHK84hWveMUrQQgsYAELWAYWr3jFK17xile84pUgBBaVgAUsA4tXvOKV4xWveMUrQQgsByxgGVi84hWvHK94xSteCUJgOWABy8DiFa945XjFK17xShACC1jAApaBxSte8YpXvOIVr3glCIEFLAcsA4tXvOIVrxyveMUrQQgsYDlgGVi84hWveOV4xSteCUJgAcsBy8DiFa94xSte8YpXvBKEwAIWsIBlYPGKV7ziFa+gxCteCUJgAQtYzsDiFa94xSteOV7xShACC1jAcgYWr3jFK17xyvGKV4IQWMACljOweMUrXvGKV7ziFa8EIbCABSxgGVi84hWveMUrXjleCUJgAQtYBpbjFa94xSte8crxShACC1jAMrAcr3jFK17xileOV4IQWMACloHleMUrXvGKV7ziFa8EIbCABSwDi1e84hWveMUrXvHKCUJgAQtYBhavHK94xSte8YpXThACC1jAMrB45XjFK17xile8coIQWMACloHFK17xile84hWveMUrQQgsYAHLwOIVr6DEK17xile8EoQOWMACloHFK145XvGKV7zilSB0wAIWsAwsXvHK8YpXvOIVrwShAxawgGVg8YpXvOIVr3jFK14JQmABC1jAMrB4xSteOV7xile8EoTAcsACloHFK17xyvGKV7zilSAElgMWsAwsXvGKV45XvOIVrwQhsBywgGVg8YpXvOIVr3jFK14JQmABC1jAMrB4xSte8crxile8EoTAApYDloHFK17xileOV7zilSAEFrAcsAwsXvGKV7xyvOIVrwQhsIBVKsLmgGVg8coZWLziFa94xSteCUJgjQVrpwYDX4gkA4tXBpaBxSteOV7xShACC1hFKZigKrAMLF7xysDiFa94xSteCUJgAaszCEPeiSQDi1cGloHFK145XvFKEAILWNU1KAgNLF7xysDiFa94xSteCUIqAWsCWCdqMKRdkWRg8crAMrB4xSvHK14JQmABSxA6A4tXBpaBxSteOV7xShACC1iC0BlYvDKwDCxe8crxileCEFjAEoTAMrB4ZWAZWLziFa94xStBCCxgLQnC9tciycDilYFlYPGKV45XvBKEwAKWL4TOwOKVgWVg8YpXjle8EoTAApYgdAYWrwwsA4tXvHK84pUgBBawBCGwDCxeGVgGFq94xSte8UoQAgtYgtDAghKvDCxe8YpXvHK8EoTAAtZFTQgsA4tXvDKheMUrXvGKV4LQAWsIWILQwOIVrwwsXvGKV7ziFZEEIbAEYW4NAsvA4hWvDCxe8YpXvOKVIAQWsDqzEFgGFq94ZWDxile84hWveCUIgTUTrNgUBJaBxSteGVi8crziFa8EIbCABSxgGVi84hWveMUrXvGKV4IQWMACljOweMUrXvGKV45XvBKEwAIWsJyBxSte8YpXvHK84pUgBBawgOUMLF7xile84hWveMUrQQgsYAELWAYWr3jFK17xildQ4pUgBBawgGVgOV7xile84hWvHK8EIbCABSwDy/GKV7ziFa945XglCIEFLGAZWI5XvOIVr3jFK17xShACC1jAMrB4xSte8YpXvOIVr5wgBBawgGVg8crxile84hWveOUEIbCABSwDi1eOV7ziFa94xSsnCIEFLGAZWLxyvOIVr3jFK17xShACC1jAMrB4xSte8YpXvOIVrwShAxawgGVg8YpXjle84hWveCUIHbCABSwDi1e8crziFa94xStB6IAFLGAZWLziFa94xSte8YpXghBYwAIWsAwsXvGKV1DiFa94xStBCCwHLGAZWLziFa8cr3jFK14JQmA5YAHLwOIVr3jleMUrXvFKEALLAQtYBhaveMUrXvGKV7zilSAEFrCABSwDi1e84hWvHK94xStBCCxgOWAZWLziFa945XjFK14JQmABywHLwOIVr3jFK8crXvFKEAILWA5YBhaveMUrXvGKV7zilSAEFrCABSwDi1e84hWveOV4xStBCCxgAcsZWLziFa94xSvHK14JQmABC1jOwOIVr3jFK145XvFKEAILWMACloHFK17xile84hWveCUIgQUsYBlYUOIVr3jFK17xyvFKEAILWMAysByveMUrXvGKV45XghBYwAKWgeV4xSte8YpXvHK8EoTAAhawDCxe8YpXvOIVr3jFK14JQmABC1gGFq8cr3jFK17xildOEAILWMAysHjleMUrXvGKV7xyghBYwAKWgcUrxyte8YpXvOIVrwQhsIAFLAOLV7ziFa94xSte8YpXghBYwAKWgcUrXjle8YpXvOKVIHTAAhawDCxe8crxile84hWvBKEDFrCAZWDxileOV7ziFa94JQiBBSxgAcvA4hWveMUrXvGKV7wShMCiErCAZWDxile8crziFa94JQiB5YAFLAOLV7zileMVr3jFK0EILAcsYBlYvOIVrxyveMUrXglCYAELWMAysHjFK17xile84hWvBCGwgOWAZWDxile84pXjFa94JQiBBSwHLAOLV7ziFa8cr3jFK0EILGA5YBlYvOIVr3jFK17xileCEFjAAhawDCxe8YpXvOIVkXjFK0EILGAByxlYvOIVr3jFK8crXglCYAELWM7A4hWveMUrXjle8UoQAgtYwHIGFq94xSte8YpXvOKVIAQWsIAFLAOLV7ziFa94xSso8UoQAgtYwDKwHK94xSte8YpXjleCEFjAApaB5XjFK17xile8crwShMACFrAMLMcrXvGKV7ziFa94JQiBBSxgGVi84hWveMUrXvGKV04QAgtYwDKweOV4xSte8YpXvHKCEFjAApaBxSvHK17xile84pUThMACFrAMLF7xile84hWveMUrXglCYAELWAYWr3hFJF7xile84pUgdMACFrAMLF7xyvGKV7ziFa8EoQMWsIBlYPGKV45XvOIVr3glCB2wgAUsA4tXvOIVr3jFK17xShACC1jAApaBxSte8QpKvOIVr3glCIHlgAUsA4tXvOKV4xWveMUrQQgsByxgGVi84hWvHK94xSteCUJgOWABy8DiFa94xSte8YpXvBKEwAIWsIBlYPGKV7zileMVr3glCIEFLAcsA4tXvOIVrxyveMUrQQgsYDlgGVi84hWveOV4xSteCUJgAQtYwDKweMUrXvGKV7ziFa8EIbCABSwkGVi84hWveMUrxyteCUJgAQtYzsDiFa94xSteOV7xShACC1jAcgYWr3jFK17xyvGKV4IQWMACFrAMLF7xile84hWveMUrQQgsYAHLwIISr3jFK17xileOV4IQWMACloHleMUrXvGKV7xyvBKEwAIWsAwsxyte8YpXvOKV45UgBBawgGVg8YpXvOIVr3jFK17xShACC1jAMrB45XjFK17xile8coIQWMACloHFK8crXvGKV7zilROEwAIWsAwsXjle8YpXvOIVr3glCIEFLGAZWLziFa94xSte8YpXghBJwAIWsAwsXvHK8YpXvOIVrwShAxawgGVg8YpXjle84hWveCUIHbCABSwDi1e8crziFa94xStBCCxgAQtYBhaveMUrXvGKV7zilSAEFpWABSwDi1e84pXjFa94xStBCCwHLGAZWLziFa8cr3jFK14JQmA5YAHLwOIVr3jleMUrXvFKEAILWMACloHFK17xile84hWveCUIgQUsBywDi1e84hWvHK94xStBCCxgOWAZWLziFa945XjFK14JQmABywHLwOIVr3jFK17xile8EoTAAhawgGVg8YpXvOIVr6DEK14JQmABC1jOwOIVr3jFK145XvFKEAILWMByBhaveMUrXvHK8YpXghBYwAKWM7B4xSte8YpXvOIVrwQhsIAFLGAZWLziFa94xSteOV4JQmABC1gGluMVr3jFK17xyvFKEAILWMAysByveMUrXvGKV45XghBYwAKWgeV4xSte8YpXvOIVrwQhsIAFLAOLV7ziFa94xSte8coJQmABC1gGFq8cr3jFK17xildOEAILWMAysHjleMUrXvGKV7xyghBYwAKWgcUrXvGKV7ziFa94xStBCCxgAcvA4hWvoMQrXvGKV7wShA5YwAKWgcUrXjle8YpXvOLV3bz6D+C8sSiKPR69AAAAAElFTkSuQmCC" artifact-kind=s.stdio.png artifact-ref="" }
 { id=section path=section.svg hash="" width=240 height=160 dpi=300 state=ready proxy-data-url="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNDAgMTYwIj48cGF0aCBkPSJNMTAgMTQwSDIzMCIgc3Ryb2tlPSIjNmU0YzM0IiBzdHJva2Utd2lkdGg9IjMiIGZpbGw9Im5vbmUiLz48cGF0aCBkPSJNNTAgMTQwVjcwTTE5MCAxNDBWNzBNMTIwIDE0MFY3MCIgc3Ryb2tlPSIjYjI3ZTUwIiBzdHJva2Utd2lkdGg9IjYiIGZpbGw9Im5vbmUiLz48cGF0aCBkPSJNMzAgNzYgMTIwIDI0IDIxMCA3NiIgc3Ryb2tlPSIjYTA0YTM0IiBzdHJva2Utd2lkdGg9IjUiIGZpbGw9Im5vbmUiLz48cGF0aCBkPSJNNTAgNzJIMTkwIiBzdHJva2U9IiM2ZTRjMzQiIHN0cm9rZS13aWR0aD0iNCIgZmlsbD0ibm9uZSIvPjxwYXRoIGQ9Ik01MCAxNTJIMTkwTTUwIDE0NnYxMk0xOTAgMTQ2djEyIiBzdHJva2U9IiMxZTI5M2IiIHN0cm9rZS13aWR0aD0iMSIgZmlsbD0ibm9uZSIvPjxjaXJjbGUgY3g9IjIxMiIgY3k9IjExOCIgcj0iMTYiIGZpbGw9IiM3ZTliNWMiLz48cGF0aCBkPSJNMjEyIDEzNHY2IiBzdHJva2U9IiM2ZTRjMzQiIHN0cm9rZS13aWR0aD0iMyIvPjwvc3ZnPg==" artifact-kind=s.stdio.svg artifact-ref="" }
 { id=pavilion path=pavilion.obj hash="" width=240 height=240 dpi=300 state=ready proxy-data-url="data:model/obj;base64,diAtNCAwIC0zCnYgNCAwIC0zCnYgNCAwLjMgLTMKdiAtNCAwLjMgLTMKdiAtNCAwIDMKdiA0IDAgMwp2IDQgMC4zIDMKdiAtNCAwLjMgMwp2IC0zLjYgMC4zIC0yLjYKdiAtMy4zIDAuMyAtMi42CnYgLTMuMyAzIC0yLjYKdiAtMy42IDMgLTIuNgp2IC0zLjYgMC4zIC0yLjMKdiAtMy4zIDAuMyAtMi4zCnYgLTMuMyAzIC0yLjMKdiAtMy42IDMgLTIuMwp2IC0zLjYgMC4zIDIuMwp2IC0zLjMgMC4zIDIuMwp2IC0zLjMgMyAyLjMKdiAtMy42IDMgMi4zCnYgLTMuNiAwLjMgMi42CnYgLTMuMyAwLjMgMi42CnYgLTMuMyAzIDIuNgp2IC0zLjYgMyAyLjYKdiAtMC4xNSAwLjMgLTIuNgp2IDAuMTUgMC4zIC0yLjYKdiAwLjE1IDMgLTIuNgp2IC0wLjE1IDMgLTIuNgp2IC0wLjE1IDAuMyAtMi4zCnYgMC4xNSAwLjMgLTIuMwp2IDAuMTUgMyAtMi4zCnYgLTAuMTUgMyAtMi4zCnYgLTAuMTUgMC4zIDIuMwp2IDAuMTUgMC4zIDIuMwp2IDAuMTUgMyAyLjMKdiAtMC4xNSAzIDIuMwp2IC0wLjE1IDAuMyAyLjYKdiAwLjE1IDAuMyAyLjYKdiAwLjE1IDMgMi42CnYgLTAuMTUgMyAyLjYKdiAzLjMgMC4zIC0yLjYKdiAzLjYgMC4zIC0yLjYKdiAzLjYgMyAtMi42CnYgMy4zIDMgLTIuNgp2IDMuMyAwLjMgLTIuMwp2IDMuNiAwLjMgLTIuMwp2IDMuNiAzIC0yLjMKdiAzLjMgMyAtMi4zCnYgMy4zIDAuMyAyLjMKdiAzLjYgMC4zIDIuMwp2IDMuNiAzIDIuMwp2IDMuMyAzIDIuMwp2IDMuMyAwLjMgMi42CnYgMy42IDAuMyAyLjYKdiAzLjYgMyAyLjYKdiAzLjMgMyAyLjYKdiAtNCAzIC0zCnYgNCAzIC0zCnYgNCAzLjI1IC0zCnYgLTQgMy4yNSAtMwp2IC00IDMgMwp2IDQgMyAzCnYgNCAzLjI1IDMKdiAtNCAzLjI1IDMKdiAtNC40IDMuMjUgLTMuNAp2IDQuNCAzLjI1IC0zLjQKdiA0LjQgNS4yIDAKdiAtNC40IDUuMiAwCnYgLTQuNCAzLjI1IDMuNAp2IDQuNCAzLjI1IDMuNApmIDEgNCAzIDIKZiA1IDYgNyA4CmYgMSAyIDYgNQpmIDMgNCA4IDcKZiAyIDMgNyA2CmYgMSA1IDggNApmIDkgMTIgMTEgMTAKZiAxMyAxNCAxNSAxNgpmIDkgMTAgMTQgMTMKZiAxMSAxMiAxNiAxNQpmIDEwIDExIDE1IDE0CmYgOSAxMyAxNiAxMgpmIDE3IDIwIDE5IDE4CmYgMjEgMjIgMjMgMjQKZiAxNyAxOCAyMiAyMQpmIDE5IDIwIDI0IDIzCmYgMTggMTkgMjMgMjIKZiAxNyAyMSAyNCAyMApmIDI1IDI4IDI3IDI2CmYgMjkgMzAgMzEgMzIKZiAyNSAyNiAzMCAyOQpmIDI3IDI4IDMyIDMxCmYgMjYgMjcgMzEgMzAKZiAyNSAyOSAzMiAyOApmIDMzIDM2IDM1IDM0CmYgMzcgMzggMzkgNDAKZiAzMyAzNCAzOCAzNwpmIDM1IDM2IDQwIDM5CmYgMzQgMzUgMzkgMzgKZiAzMyAzNyA0MCAzNgpmIDQxIDQ0IDQzIDQyCmYgNDUgNDYgNDcgNDgKZiA0MSA0MiA0NiA0NQpmIDQzIDQ0IDQ4IDQ3CmYgNDIgNDMgNDcgNDYKZiA0MSA0NSA0OCA0NApmIDQ5IDUyIDUxIDUwCmYgNTMgNTQgNTUgNTYKZiA0OSA1MCA1NCA1MwpmIDUxIDUyIDU2IDU1CmYgNTAgNTEgNTUgNTQKZiA0OSA1MyA1NiA1MgpmIDU3IDYwIDU5IDU4CmYgNjEgNjIgNjMgNjQKZiA1NyA1OCA2MiA2MQpmIDU5IDYwIDY0IDYzCmYgNTggNTkgNjMgNjIKZiA1NyA2MSA2NCA2MApmIDY1IDY4IDY3IDY2CmYgNjggNjkgNzAgNjcKZiA2NSA2OSA2OApmIDY2IDY3IDcwCmYgNjUgNjYgNzAgNjkK" artifact-kind=s.stdio.obj artifact-ref="" }
] parent-pages=[
 { id=parent-log name="Log page / Protokollseite" width=595 height=842 layer-ids=[ layer-parent-log-furniture ]
 frames {
 rect id=running-rule layer-id=layer-parent-log-furniture fill=0.4314,0.298,0.2039,1
 bounds {
 x=40 y=800 width=515 height=1 rotation=0
 }
 text id=running-line layer-id=layer-parent-log-furniture story-id=running columns=1 wrap-mode=box
 bounds {
 x=40 y=806 width=515 height=12 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=12
 }
}
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-parent-log-furniture "Page furniture / Seitenelemente" true true [ running-rule running-line ]
} }
] spreads=[
 { id=spread-01 name="Spread 1 / Doppelseite 1" page-ids=[ page-01 ] }
 { id=spread-02 name="Spread 2 / Doppelseite 2" page-ids=[ page-02 page-03 ] }
 { id=spread-03 name="Spread 3 / Doppelseite 3" page-ids=[ page-04 page-05 ] }
 { id=spread-04 name="Spread 4 / Doppelseite 4" page-ids=[ page-06 page-07 ] }
 { id=spread-05 name="Spread 5 / Doppelseite 5" page-ids=[ page-08 page-09 ] }
 { id=spread-06 name="Spread 6 / Doppelseite 6" page-ids=[ page-10 page-11 ] }
 { id=spread-07 name="Spread 7 / Doppelseite 7" page-ids=[ page-12 page-13 ] }
 { id=spread-08 name="Spread 8 / Doppelseite 8" page-ids=[ page-14 page-15 ] }
 { id=spread-09 name="Spread 9 / Doppelseite 9" page-ids=[ page-16 page-17 ] }
 { id=spread-10 name="Spread 10 / Doppelseite 10" page-ids=[ page-18 page-19 ] }
 { id=spread-11 name="Spread 11 / Doppelseite 11" page-ids=[ page-20 ] }
] pages=[
 { id=page-01 name="1 Site survey / Bestandsaufnahme" spread-id=spread-01 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-01-content ]
 frames {
 rect id=p01-band layer-id=layer-page-01-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p01-title layer-id=layer-page-01-content story-id=p01-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p01-en-1 layer-id=layer-page-01-content story-id=p01-en thread-next=p01-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p01-en-2 layer-id=layer-page-01-content story-id=p01-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p01-de-1 layer-id=layer-page-01-content story-id=p01-de thread-next=p01-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p01-de-2 layer-id=layer-page-01-content story-id=p01-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p01-figure layer-id=layer-page-01-content card-kind=vector content="{\"fit\":\"contain\"}" link-id=section
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p01-status layer-id=layer-page-01-content card-kind=shape content="{\"corners\":4,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p01-checklist layer-id=layer-page-01-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 1 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** rain / Regen\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p01-photo layer-id=layer-page-01-content link-id=timber
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-01-content "Content / Inhalt" true false [ p01-band p01-title p01-en-1 p01-en-2 p01-de-1 p01-de-2 p01-figure p01-status p01-checklist p01-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-02 name="2 Soil and water / Boden und Wasser" spread-id=spread-02 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-02-content ]
 frames {
 rect id=p02-band layer-id=layer-page-02-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p02-title layer-id=layer-page-02-content story-id=p02-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p02-en-1 layer-id=layer-page-02-content story-id=p02-en thread-next=p02-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p02-en-2 layer-id=layer-page-02-content story-id=p02-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p02-de-1 layer-id=layer-page-02-content story-id=p02-de thread-next=p02-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p02-de-2 layer-id=layer-page-02-content story-id=p02-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p02-figure layer-id=layer-page-02-content card-kind=model content="{\"pitch\":22,\"yaw\":-130}" link-id=pavilion
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p02-status layer-id=layer-page-02-content card-kind=shape content="{\"corners\":5,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p02-checklist layer-id=layer-page-02-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 2 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** sun / Sonne\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p02-photo layer-id=layer-page-02-content link-id=facade
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-02-content "Content / Inhalt" true false [ p02-band p02-title p02-en-1 p02-en-2 p02-de-1 p02-de-2 p02-figure p02-status p02-checklist p02-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-03 name="3 Foundations / Fundamente" spread-id=spread-02 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-03-content ]
 frames {
 rect id=p03-band layer-id=layer-page-03-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p03-title layer-id=layer-page-03-content story-id=p03-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p03-en-1 layer-id=layer-page-03-content story-id=p03-en thread-next=p03-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p03-en-2 layer-id=layer-page-03-content story-id=p03-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p03-de-1 layer-id=layer-page-03-content story-id=p03-de thread-next=p03-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p03-de-2 layer-id=layer-page-03-content story-id=p03-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p03-figure layer-id=layer-page-03-content card-kind=image content="{\"fit\":\"cover\",\"radius\":6}" link-id=facade
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p03-status layer-id=layer-page-03-content card-kind=shape content="{\"corners\":6,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p03-checklist layer-id=layer-page-03-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 3 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** dry / trocken\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p03-photo layer-id=layer-page-03-content link-id=plan
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-03-content "Content / Inhalt" true false [ p03-band p03-title p03-en-1 p03-en-2 p03-de-1 p03-de-2 p03-figure p03-status p03-checklist p03-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-04 name="4 Timber order / Holzbestellung" spread-id=spread-03 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-04-content ]
 frames {
 rect id=p04-band layer-id=layer-page-04-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p04-title layer-id=layer-page-04-content story-id=p04-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p04-en-1 layer-id=layer-page-04-content story-id=p04-en thread-next=p04-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p04-en-2 layer-id=layer-page-04-content story-id=p04-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p04-de-1 layer-id=layer-page-04-content story-id=p04-de thread-next=p04-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p04-de-2 layer-id=layer-page-04-content story-id=p04-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p04-figure layer-id=layer-page-04-content card-kind=vector content="{\"fit\":\"contain\"}" link-id=section
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p04-status layer-id=layer-page-04-content card-kind=shape content="{\"corners\":7,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p04-checklist layer-id=layer-page-04-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 4 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** rain / Regen\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p04-photo layer-id=layer-page-04-content link-id=timber
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-04-content "Content / Inhalt" true false [ p04-band p04-title p04-en-1 p04-en-2 p04-de-1 p04-de-2 p04-figure p04-status p04-checklist p04-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-05 name="5 Posts / Pfosten" spread-id=spread-03 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-05-content ]
 frames {
 rect id=p05-band layer-id=layer-page-05-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p05-title layer-id=layer-page-05-content story-id=p05-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p05-en-1 layer-id=layer-page-05-content story-id=p05-en thread-next=p05-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p05-en-2 layer-id=layer-page-05-content story-id=p05-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p05-de-1 layer-id=layer-page-05-content story-id=p05-de thread-next=p05-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p05-de-2 layer-id=layer-page-05-content story-id=p05-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p05-figure layer-id=layer-page-05-content card-kind=model content="{\"pitch\":22,\"yaw\":-55}" link-id=pavilion
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p05-status layer-id=layer-page-05-content card-kind=shape content="{\"corners\":8,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p05-checklist layer-id=layer-page-05-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 5 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** sun / Sonne\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p05-photo layer-id=layer-page-05-content link-id=facade
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-05-content "Content / Inhalt" true false [ p05-band p05-title p05-en-1 p05-en-2 p05-de-1 p05-de-2 p05-figure p05-status p05-checklist p05-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-06 name="6 Beams / Balken" spread-id=spread-04 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-06-content ]
 frames {
 rect id=p06-band layer-id=layer-page-06-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p06-title layer-id=layer-page-06-content story-id=p06-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p06-en-1 layer-id=layer-page-06-content story-id=p06-en thread-next=p06-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p06-en-2 layer-id=layer-page-06-content story-id=p06-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p06-de-1 layer-id=layer-page-06-content story-id=p06-de thread-next=p06-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p06-de-2 layer-id=layer-page-06-content story-id=p06-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p06-figure layer-id=layer-page-06-content card-kind=image content="{\"fit\":\"cover\",\"radius\":6}" link-id=facade
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p06-status layer-id=layer-page-06-content card-kind=shape content="{\"corners\":3,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p06-checklist layer-id=layer-page-06-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 6 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** dry / trocken\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p06-photo layer-id=layer-page-06-content link-id=plan
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-06-content "Content / Inhalt" true false [ p06-band p06-title p06-en-1 p06-en-2 p06-de-1 p06-de-2 p06-figure p06-status p06-checklist p06-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-07 name="7 Braces / Streben" spread-id=spread-04 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-07-content ]
 frames {
 rect id=p07-band layer-id=layer-page-07-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p07-title layer-id=layer-page-07-content story-id=p07-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p07-en-1 layer-id=layer-page-07-content story-id=p07-en thread-next=p07-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p07-en-2 layer-id=layer-page-07-content story-id=p07-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p07-de-1 layer-id=layer-page-07-content story-id=p07-de thread-next=p07-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p07-de-2 layer-id=layer-page-07-content story-id=p07-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p07-figure layer-id=layer-page-07-content card-kind=vector content="{\"fit\":\"contain\"}" link-id=section
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p07-status layer-id=layer-page-07-content card-kind=shape content="{\"corners\":4,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p07-checklist layer-id=layer-page-07-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 7 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** rain / Regen\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p07-photo layer-id=layer-page-07-content link-id=timber
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-07-content "Content / Inhalt" true false [ p07-band p07-title p07-en-1 p07-en-2 p07-de-1 p07-de-2 p07-figure p07-status p07-checklist p07-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-08 name="8 Rafters / Sparren" spread-id=spread-05 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-08-content ]
 frames {
 rect id=p08-band layer-id=layer-page-08-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p08-title layer-id=layer-page-08-content story-id=p08-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p08-en-1 layer-id=layer-page-08-content story-id=p08-en thread-next=p08-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p08-en-2 layer-id=layer-page-08-content story-id=p08-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p08-de-1 layer-id=layer-page-08-content story-id=p08-de thread-next=p08-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p08-de-2 layer-id=layer-page-08-content story-id=p08-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p08-figure layer-id=layer-page-08-content card-kind=model content="{\"pitch\":22,\"yaw\":20}" link-id=pavilion
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p08-status layer-id=layer-page-08-content card-kind=shape content="{\"corners\":5,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p08-checklist layer-id=layer-page-08-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 8 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** sun / Sonne\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p08-photo layer-id=layer-page-08-content link-id=facade
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-08-content "Content / Inhalt" true false [ p08-band p08-title p08-en-1 p08-en-2 p08-de-1 p08-de-2 p08-figure p08-status p08-checklist p08-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-09 name="9 Roofing / Dachdeckung" spread-id=spread-05 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-09-content ]
 frames {
 rect id=p09-band layer-id=layer-page-09-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p09-title layer-id=layer-page-09-content story-id=p09-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p09-en-1 layer-id=layer-page-09-content story-id=p09-en thread-next=p09-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p09-en-2 layer-id=layer-page-09-content story-id=p09-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p09-de-1 layer-id=layer-page-09-content story-id=p09-de thread-next=p09-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p09-de-2 layer-id=layer-page-09-content story-id=p09-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p09-figure layer-id=layer-page-09-content card-kind=image content="{\"fit\":\"cover\",\"radius\":6}" link-id=facade
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p09-status layer-id=layer-page-09-content card-kind=shape content="{\"corners\":6,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p09-checklist layer-id=layer-page-09-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 9 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** dry / trocken\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p09-photo layer-id=layer-page-09-content link-id=plan
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-09-content "Content / Inhalt" true false [ p09-band p09-title p09-en-1 p09-en-2 p09-de-1 p09-de-2 p09-figure p09-status p09-checklist p09-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-10 name="10 Gutters / Dachrinnen" spread-id=spread-06 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-10-content ]
 frames {
 rect id=p10-band layer-id=layer-page-10-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p10-title layer-id=layer-page-10-content story-id=p10-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p10-en-1 layer-id=layer-page-10-content story-id=p10-en thread-next=p10-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p10-en-2 layer-id=layer-page-10-content story-id=p10-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p10-de-1 layer-id=layer-page-10-content story-id=p10-de thread-next=p10-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p10-de-2 layer-id=layer-page-10-content story-id=p10-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p10-figure layer-id=layer-page-10-content card-kind=vector content="{\"fit\":\"contain\"}" link-id=section
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p10-status layer-id=layer-page-10-content card-kind=shape content="{\"corners\":7,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p10-checklist layer-id=layer-page-10-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 10 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** rain / Regen\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p10-photo layer-id=layer-page-10-content link-id=timber
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-10-content "Content / Inhalt" true false [ p10-band p10-title p10-en-1 p10-en-2 p10-de-1 p10-de-2 p10-figure p10-status p10-checklist p10-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-11 name="11 Floor joists / Bodenbalken" spread-id=spread-06 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-11-content ]
 frames {
 rect id=p11-band layer-id=layer-page-11-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p11-title layer-id=layer-page-11-content story-id=p11-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p11-en-1 layer-id=layer-page-11-content story-id=p11-en thread-next=p11-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p11-en-2 layer-id=layer-page-11-content story-id=p11-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p11-de-1 layer-id=layer-page-11-content story-id=p11-de thread-next=p11-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p11-de-2 layer-id=layer-page-11-content story-id=p11-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p11-figure layer-id=layer-page-11-content card-kind=model content="{\"pitch\":22,\"yaw\":95}" link-id=pavilion
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p11-status layer-id=layer-page-11-content card-kind=shape content="{\"corners\":8,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p11-checklist layer-id=layer-page-11-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 11 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** sun / Sonne\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p11-photo layer-id=layer-page-11-content link-id=facade
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-11-content "Content / Inhalt" true false [ p11-band p11-title p11-en-1 p11-en-2 p11-de-1 p11-de-2 p11-figure p11-status p11-checklist p11-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-12 name="12 Floor boards / Bodenbretter" spread-id=spread-07 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-12-content ]
 frames {
 rect id=p12-band layer-id=layer-page-12-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p12-title layer-id=layer-page-12-content story-id=p12-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p12-en-1 layer-id=layer-page-12-content story-id=p12-en thread-next=p12-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p12-en-2 layer-id=layer-page-12-content story-id=p12-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p12-de-1 layer-id=layer-page-12-content story-id=p12-de thread-next=p12-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p12-de-2 layer-id=layer-page-12-content story-id=p12-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p12-figure layer-id=layer-page-12-content card-kind=image content="{\"fit\":\"cover\",\"radius\":6}" link-id=facade
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p12-status layer-id=layer-page-12-content card-kind=shape content="{\"corners\":3,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p12-checklist layer-id=layer-page-12-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 12 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** dry / trocken\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p12-photo layer-id=layer-page-12-content link-id=plan
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-12-content "Content / Inhalt" true false [ p12-band p12-title p12-en-1 p12-en-2 p12-de-1 p12-de-2 p12-figure p12-status p12-checklist p12-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-13 name="13 Steps / Stufen" spread-id=spread-07 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-13-content ]
 frames {
 rect id=p13-band layer-id=layer-page-13-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p13-title layer-id=layer-page-13-content story-id=p13-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p13-en-1 layer-id=layer-page-13-content story-id=p13-en thread-next=p13-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p13-en-2 layer-id=layer-page-13-content story-id=p13-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p13-de-1 layer-id=layer-page-13-content story-id=p13-de thread-next=p13-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p13-de-2 layer-id=layer-page-13-content story-id=p13-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p13-figure layer-id=layer-page-13-content card-kind=vector content="{\"fit\":\"contain\"}" link-id=section
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p13-status layer-id=layer-page-13-content card-kind=shape content="{\"corners\":4,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p13-checklist layer-id=layer-page-13-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 13 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** rain / Regen\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p13-photo layer-id=layer-page-13-content link-id=timber
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-13-content "Content / Inhalt" true false [ p13-band p13-title p13-en-1 p13-en-2 p13-de-1 p13-de-2 p13-figure p13-status p13-checklist p13-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-14 name="14 Railing / Geländer" spread-id=spread-08 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-14-content ]
 frames {
 rect id=p14-band layer-id=layer-page-14-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p14-title layer-id=layer-page-14-content story-id=p14-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p14-en-1 layer-id=layer-page-14-content story-id=p14-en thread-next=p14-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p14-en-2 layer-id=layer-page-14-content story-id=p14-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p14-de-1 layer-id=layer-page-14-content story-id=p14-de thread-next=p14-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p14-de-2 layer-id=layer-page-14-content story-id=p14-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p14-figure layer-id=layer-page-14-content card-kind=model content="{\"pitch\":22,\"yaw\":170}" link-id=pavilion
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p14-status layer-id=layer-page-14-content card-kind=shape content="{\"corners\":5,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p14-checklist layer-id=layer-page-14-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 14 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** sun / Sonne\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p14-photo layer-id=layer-page-14-content link-id=facade
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-14-content "Content / Inhalt" true false [ p14-band p14-title p14-en-1 p14-en-2 p14-de-1 p14-de-2 p14-figure p14-status p14-checklist p14-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-15 name="15 Lighting / Beleuchtung" spread-id=spread-08 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-15-content ]
 frames {
 rect id=p15-band layer-id=layer-page-15-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p15-title layer-id=layer-page-15-content story-id=p15-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p15-en-1 layer-id=layer-page-15-content story-id=p15-en thread-next=p15-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p15-en-2 layer-id=layer-page-15-content story-id=p15-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p15-de-1 layer-id=layer-page-15-content story-id=p15-de thread-next=p15-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p15-de-2 layer-id=layer-page-15-content story-id=p15-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p15-figure layer-id=layer-page-15-content card-kind=image content="{\"fit\":\"cover\",\"radius\":6}" link-id=facade
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p15-status layer-id=layer-page-15-content card-kind=shape content="{\"corners\":6,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p15-checklist layer-id=layer-page-15-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 15 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** dry / trocken\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p15-photo layer-id=layer-page-15-content link-id=plan
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-15-content "Content / Inhalt" true false [ p15-band p15-title p15-en-1 p15-en-2 p15-de-1 p15-de-2 p15-figure p15-status p15-checklist p15-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-16 name="16 Planting / Bepflanzung" spread-id=spread-09 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-16-content ]
 frames {
 rect id=p16-band layer-id=layer-page-16-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p16-title layer-id=layer-page-16-content story-id=p16-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p16-en-1 layer-id=layer-page-16-content story-id=p16-en thread-next=p16-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p16-en-2 layer-id=layer-page-16-content story-id=p16-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p16-de-1 layer-id=layer-page-16-content story-id=p16-de thread-next=p16-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p16-de-2 layer-id=layer-page-16-content story-id=p16-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p16-figure layer-id=layer-page-16-content card-kind=vector content="{\"fit\":\"contain\"}" link-id=section
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p16-status layer-id=layer-page-16-content card-kind=shape content="{\"corners\":7,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p16-checklist layer-id=layer-page-16-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 16 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** rain / Regen\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p16-photo layer-id=layer-page-16-content link-id=timber
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-16-content "Content / Inhalt" true false [ p16-band p16-title p16-en-1 p16-en-2 p16-de-1 p16-de-2 p16-figure p16-status p16-checklist p16-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-17 name="17 Drainage / Entwässerung" spread-id=spread-09 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-17-content ]
 frames {
 rect id=p17-band layer-id=layer-page-17-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p17-title layer-id=layer-page-17-content story-id=p17-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p17-en-1 layer-id=layer-page-17-content story-id=p17-en thread-next=p17-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p17-en-2 layer-id=layer-page-17-content story-id=p17-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p17-de-1 layer-id=layer-page-17-content story-id=p17-de thread-next=p17-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p17-de-2 layer-id=layer-page-17-content story-id=p17-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p17-figure layer-id=layer-page-17-content card-kind=model content="{\"pitch\":22,\"yaw\":-115}" link-id=pavilion
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p17-status layer-id=layer-page-17-content card-kind=shape content="{\"corners\":8,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p17-checklist layer-id=layer-page-17-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 17 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** sun / Sonne\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p17-photo layer-id=layer-page-17-content link-id=facade
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-17-content "Content / Inhalt" true false [ p17-band p17-title p17-en-1 p17-en-2 p17-de-1 p17-de-2 p17-figure p17-status p17-checklist p17-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-18 name="18 Handover / Übergabe" spread-id=spread-10 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-18-content ]
 frames {
 rect id=p18-band layer-id=layer-page-18-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p18-title layer-id=layer-page-18-content story-id=p18-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p18-en-1 layer-id=layer-page-18-content story-id=p18-en thread-next=p18-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p18-en-2 layer-id=layer-page-18-content story-id=p18-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p18-de-1 layer-id=layer-page-18-content story-id=p18-de thread-next=p18-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p18-de-2 layer-id=layer-page-18-content story-id=p18-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p18-figure layer-id=layer-page-18-content card-kind=image content="{\"fit\":\"cover\",\"radius\":6}" link-id=facade
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p18-status layer-id=layer-page-18-content card-kind=shape content="{\"corners\":3,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p18-checklist layer-id=layer-page-18-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 18 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** dry / trocken\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p18-photo layer-id=layer-page-18-content link-id=plan
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-18-content "Content / Inhalt" true false [ p18-band p18-title p18-en-1 p18-en-2 p18-de-1 p18-de-2 p18-figure p18-status p18-checklist p18-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-19 name="19 Maintenance / Unterhalt" spread-id=spread-10 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-19-content ]
 frames {
 rect id=p19-band layer-id=layer-page-19-content fill=0.6275,0.2902,0.2039,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p19-title layer-id=layer-page-19-content story-id=p19-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p19-en-1 layer-id=layer-page-19-content story-id=p19-en thread-next=p19-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p19-en-2 layer-id=layer-page-19-content story-id=p19-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p19-de-1 layer-id=layer-page-19-content story-id=p19-de thread-next=p19-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p19-de-2 layer-id=layer-page-19-content story-id=p19-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p19-figure layer-id=layer-page-19-content card-kind=vector content="{\"fit\":\"contain\"}" link-id=section
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p19-status layer-id=layer-page-19-content card-kind=shape content="{\"corners\":4,\"fill\":\"#f0b056ff\",\"regular\":true,\"shape\":\"polygon\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p19-checklist layer-id=layer-page-19-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 19 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** rain / Regen\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p19-photo layer-id=layer-page-19-content link-id=timber
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-19-content "Content / Inhalt" true false [ p19-band p19-title p19-en-1 p19-en-2 p19-de-1 p19-de-2 p19-figure p19-status p19-checklist p19-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
 { id=page-20 name="20 Reuse / Wiederverwendung" spread-id=spread-11 parent-page-id=parent-log width=595 height=842
 margins {
 top=48 right=40 bottom=48 left=40
 }
 columns {
 count=2 gutter=19
 }
 layer-ids=[ layer-page-20-content ]
 frames {
 rect id=p20-band layer-id=layer-page-20-content fill=0.4941,0.6078,0.3608,1
 bounds {
 x=40 y=48 width=515 height=6 rotation=0
 }
 text id=p20-title layer-id=layer-page-20-content story-id=p20-title columns=1 wrap-mode=box
 bounds {
 x=40 y=66 width=515 height=24 rotation=0
 }
 inset {
 x=0 y=0 width=515 height=24
 }
 text id=p20-en-1 layer-id=layer-page-20-content story-id=p20-en thread-next=p20-en-2 columns=1 wrap-mode=box
 bounds {
 x=40 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p20-en-2 layer-id=layer-page-20-content story-id=p20-en columns=1 wrap-mode=box
 bounds {
 x=40 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 text id=p20-de-1 layer-id=layer-page-20-content story-id=p20-de thread-next=p20-de-2 columns=1 wrap-mode=box
 bounds {
 x=307 y=104 width=248 height=70 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=70
 }
 text id=p20-de-2 layer-id=layer-page-20-content story-id=p20-de columns=1 wrap-mode=box
 bounds {
 x=307 y=188 width=248 height=168 rotation=0
 }
 inset {
 x=0 y=0 width=248 height=168
 }
 card id=p20-figure layer-id=layer-page-20-content card-kind=model content="{\"pitch\":22,\"yaw\":-40}" link-id=pavilion
 bounds {
 x=40 y=412 width=515 height=270 rotation=0
 }
 card id=p20-status layer-id=layer-page-20-content card-kind=shape content="{\"corners\":5,\"fill\":\"#7e9b5cff\",\"regular\":true,\"shape\":\"star\"}"
 bounds {
 x=40 y=700 width=90 height=90 rotation=0
 }
 card id=p20-checklist layer-id=layer-page-20-content card-kind=text content="{\"fontSize\":10,\"markdown\":\"- **Done / Erledigt:** 20 of / von 20\\n- **Crew / Team:** 3\\n- **Weather / Wetter:** sun / Sonne\",\"padding\":0}"
 bounds {
 x=146 y=700 width=230 height=90 rotation=0
 }
 image id=p20-photo layer-id=layer-page-20-content link-id=facade
 bounds {
 x=420 y=700 width=135 height=90 rotation=0
 }
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
40 400 515 0
 }
 layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {
layer-page-20-content "Content / Inhalt" true false [ p20-band p20-title p20-en-1 p20-en-2 p20-de-1 p20-de-2 p20-figure p20-status p20-checklist p20-photo ]
}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {

 } }
]
