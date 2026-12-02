"""🧊 Four suspended air diffuser tiers"""
from plant_studio import Plant
s=Plant("ceiling-diffuser","powder-coated-steel","galvanised-steel","🔌️appliances")
s.cut("""
slab body ceiling-flange D|.027 .05 -.298 -.24 -.24 -.298 .24 -.298 .298 -.24 .298 .24 .24 .298 -.24 .298 -.298 .24|.027 .05 -.298 -.24 -.24 -.298 .24 -.298 .298 -.24 .298 .24 .24 .298 -.24 .298 -.298 .24|.027 .05 -.298 -.24 -.24 -.298 .24 -.298 .298 -.24 .298 .24 .24 .298 -.24 .298 -.298 .24|.027 .05 -.298 -.24 -.24 -.298 .24 -.298 .298 -.24 .298 .24 .24 .298 -.24 .298 -.298 .24
crystal body guide-cone H|-.254 .254 -.011 .034 -.254 .254 .017 .15|-.254 .254 -.011 .034 -.254 .254 .022 .15|-.254 .254 -.011 .034 -.254 .254 .03 .15|-.254 .254 -.011 .034 -.254 .254 .038 .15
crystal body lower-cone L|-.201 .201 -.044 -.008 -.201 .201 .014 .17|-.201 .201 -.044 -.008 -.201 .201 .018 .17|-.201 .201 -.044 -.008 -.201 .201 .024 .17|-.201 .201 -.044 -.008 -.201 .201 .031 .17
crystal body floating-centre C|-.134 .134 -.07 -.042 -.134 .134 .018 .2|-.134 .134 -.07 -.042 -.134 .134 .022 .2|-.134 .134 -.07 -.042 -.134 .134 .027 .2|-.134 .134 -.07 -.042 -.134 .134 .035 .2
slab body corner-tick O|-.044 -.039 .196 .153 .204 .151 .204 .187 .176 .204 .167 .204|-.044 -.039 .196 .153 .204 .151 .204 .187 .176 .204 .167 .204|-|-
""")
s.finish(["Four suspended air diffuser tiers","Vier schwebende Luftauslassstufen","Square shallow face slopes inward to an illuminated centre","Flache quadratische Front fällt zur leuchtenden Mitte ab"],[["Tiered square deflectors","Gestufte quadratische Leitflächen","Mounting screws","Montageschrauben"],["Wider corner faces","Breitere Eckflächen","Rebate detail","Falzdetail"],["Larger lower bevel","Größere untere Fase","Corner tick","Eckmarke"],["Deep central plate","Tiefe Mittelplatte","Fine marking","Feine Markierung"]])
