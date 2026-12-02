"""🧊 A tall patio heater has a bright burner beneath a broad reflector."""
from plant_studio import Plant
s=Plant("patio-heater","powder-steel","alu-reflector","🪑️objects")
s.cut("""
turn base drum H|1 0 .224 .055 .235 .09 .211 .685 .192 .755 .113|1 0 .224 .065 .235 .09 .211 .685 .195 .755 .113|1 0 .224 .078 .235 .09 .211 .685 .199 .755 .113|1 0 .224 .095 .235 .125 .211 .685 .205 .755 .113
turn pole pole L@stainless-brushed|1 -.025 .034 .968 .029|1 -.025 .038 .968 .034|1 -.025 .045 .968 .040|1 -.025 .056 .968 .052
turn burner-head burner C@stainless-hot|1 0 .092 .077 .12 .328 .12 .369 .095|1 0 .095 .077 .12 .328 .12 .369 .095|1 0 .10 .077 .12 .328 .12 .369 .095|1 0 .11 .077 .12 .328 .12 .369 .095
turn reflector reflector L@alu-reflector|1 0 .109 .082 .40 .113 .39 .224 .12|1 0 .114 .082 .40 .119 .39 .224 .12|1 0 .121 .082 .40 .127 .39 .224 .12|1 0 .131 .082 .40 .14 .39 .224 .12
crystal door access O@powder-steel|-.143 .143 .100 .66 -.210 -.16 .018 .14|-.143 .143 .095 .66 -.210 -.16 .023 .17|-.143 .143 .088 .66 -.210 -.16 .029 .20|-.143 .143 .076 .66 -.210 -.16 .037 .23
crystal base wheel-a D@plastic-black|-.306 -.215 .004 .095 -.18 -.127 .022 .14|-.306 -.215 .004 .095 -.18 -.122 .027 .17|-.306 -.215 .004 .095 -.18 -.115 .033 .20|-.306 -.215 .004 .095 -.18 -.106 .039 .23
crystal base wheel-b D@plastic-black|-.306 -.215 .004 .095 .127 .18 .022 .14|-.306 -.215 .004 .095 .122 .18 .027 .17|-.306 -.215 .004 .095 .115 .18 .033 .20|-.306 -.215 .004 .095 .106 .18 .039 .23
""")
s.finish(["A tall patio heater has a bright burner beneath a broad reflector.","Ein hoher Terrassenheizer trägt einen leuchtenden Brenner unter einem breiten Reflektor.","The reflector extends beyond the bottle housing on its slender post.","Der Reflektor ragt über das Flaschengehäuse an seiner schlanken Säule hinaus."],[["Burner, access door and wheels","Brenner, Tür und Rollen","Mesh wires","Maschendrähte"],["Reflector above exposed pole","Reflektor über freier Stange","Vent holes","Lüftungslöcher"],["Wide mushroom head","Breiter Pilzkopf","Controls","Regler"],["Tall post over drum","Hohe Säule über Tonne","Panel screws","Blechschrauben"]])
