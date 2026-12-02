"""🧊 Portable fan heater with a cut-through grip"""
from plant_studio import Plant
s=Plant("electric-fan-heater","abs-cream","pc-heat","🔌️appliances")
s.cut("""
crystal body thermal-shell H|-.098 .094 0 .253 -.114 .114 .024 .19|-.098 .094 0 .253 -.114 .114 .03 .19|-.098 .094 0 .253 -.114 .114 .038 .19|-.098 .094 0 .253 -.114 .114 .045 .19
crystal body intake V|-.098 -.081 .057 .226 -.09 .09 .024 .15|-.098 -.081 .057 .226 -.09 .09 .028 .15|-.098 -.081 .057 .226 -.09 .09 .035 .15|-.098 -.081 .057 .226 -.09 .09 .041 .15
crystal body grip-left D|-.044 .034 .244 .31 -.09 -.056 .013 .18|-.044 .034 .244 .31 -.09 -.056 .013 .18|-.044 .034 .244 .31 -.09 -.056 .013 .18|-.044 .034 .244 .31 -.09 -.056 .013 .18
crystal body grip-right D|-.044 .034 .244 .31 .056 .09 .013 .18|-.044 .034 .244 .31 .056 .09 .013 .18|-.044 .034 .244 .31 .056 .09 .013 .18|-.044 .034 .244 .31 .056 .09 .013 .18
crystal body grip L|-.046 .035 .282 .31 -.087 .087 .01 .2|-.046 .035 .282 .31 -.087 .087 .01 .2|-.046 .035 .282 .31 -.087 .087 .01 .2|-.046 .035 .282 .31 -.087 .087 .01 .2
cross fan vortex C|-.064 .064 -.02 -.016 .018 -.021 .017 .013 -.018 .021|-.064 .064 -.02 -.016 .018 -.021 .017 .013 -.018 .021|-.064 .064 -.02 -.016 .018 -.021 .017 .013 -.018 .021|-.064 .064 -.02 -.016 .018 -.021 .017 .013 -.018 .021
crystal knob dial C|-.022 .022 .163 .204 -.126 -.111 .009 .19|-.022 .022 .163 .204 -.127 -.111 .009 .19|-.022 .022 .163 .204 -.126 -.111 .009 .19|-.022 .022 .163 .204 -.114 -.111 .009 .19
""")
s.finish(["Portable fan heater with a cut-through grip","Tragbarer Heizlüfter mit ausgespartem Griff","Wide front grille below the bridge handle","Breites Frontgitter unter dem Bügelgriff"],[["Separate grip shoulders","Getrennte Griffschultern","Screw caps","Schraubkappen"],["Chamfered dial","Gefaster Drehknopf","Scale legend","Skalenlegende"],["Wider case bevel","Breitere Gehäusefase","Intake lines","Einlasslinien"],["Flush side control","Bündiger Seitenregler","Dial relief","Knopfrelief"]])
