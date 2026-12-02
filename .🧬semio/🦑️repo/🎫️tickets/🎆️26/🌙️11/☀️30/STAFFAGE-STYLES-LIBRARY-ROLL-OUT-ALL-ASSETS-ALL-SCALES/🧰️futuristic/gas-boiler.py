"""🧊 Wall boiler with recessed service panel"""
from plant_studio import Plant
s=Plant("gas-boiler","painted-steel","polycarbonate","🔌️appliances")
s.cut("""
crystal casing wall-case H|-.22 .22 .05 .77 -.165 .175 .032 .16|-.22 .22 .05 .77 -.165 .175 .044 .16|-.22 .22 .05 .77 -.165 .175 .055 .16|-.22 .22 .05 .77 -.165 .175 .068 .16
crystal casing service-face L|-.193 .193 .108 .64 -.166 -.144 .035 .21|-.193 .193 .108 .64 -.166 -.144 .04 .21|-.193 .193 .108 .64 -.166 -.144 .05 .21|-.193 .193 .108 .64 -.166 -.144 .06 .21
crystal flame-tall sight O@sight-glass|-.026 .026 .541 .579 -.169 -.12 .011 .21|-.026 .026 .541 .579 -.168 -.12 .011 .21|-.026 .026 .541 .579 -.165 -.12 .011 .21|-.026 .026 .541 .579 -.165 -.12 .011 .21
crystal flame pilot C|-.018 .018 .541 .56 -.171 -.13 .006 .18|-.018 .018 .541 .56 -.169 -.13 .006 .18|-.018 .018 .541 .56 -.165 -.13 .006 .18|-.018 .018 .541 .56 -.165 -.13 .006 .18
crystal mode-knob selector D|.012 .068 .112 .168 -.176 -.149 .009 .16|.012 .068 .112 .168 -.175 -.149 .009 .16|.012 .068 .112 .168 -.165 -.149 .009 .16|.012 .068 .112 .168 -.165 -.149 .009 .16
crystal collar flue D|-.063 .063 .76 .82 -.022 .103 .018 .22|-.063 .063 .76 .82 -.022 .103 .018 .22|-.063 .063 .76 .82 -.022 .103 .018 .22|-.063 .063 .76 .82 -.022 .103 .018 .22
crystal connections manifold L@brass|-.173 .173 0 .057 .057 .084 .009 .16|-.173 .173 0 .057 .057 .084 .009 .16|-.173 .173 0 .057 .057 .084 .009 .16|-.173 .173 0 .057 .057 .084 .009 .16
""")
s.finish(["Wall boiler with recessed service panel","Wandkessel mit eingelassener Serviceplatte","Tall enclosure between the lower manifold and flue collar","Hohes Gehäuse zwischen Sammelleitung und Abgaskragen"],[["Inset pilot and selector","Eingesetzte Flamme und Wahlschalter","Pipe threads","Rohrgewinde"],["Folded service face","Gefaltete Servicefront","Warning labels","Warnschilder"],["Flush mode control","Bündiger Betriebswahlschalter","Knob knurling","Knopfrändelung"],["Broader bevelled shell","Breiter gefastes Gehäuse","Panel fixings","Plattenbefestigung"]])
