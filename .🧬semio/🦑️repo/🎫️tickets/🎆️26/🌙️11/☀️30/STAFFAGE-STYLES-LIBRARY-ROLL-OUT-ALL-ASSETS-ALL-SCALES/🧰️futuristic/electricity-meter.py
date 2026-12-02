"""🧊 Sealed electricity meter with a visible rotating disc"""
from plant_studio import Plant
s=Plant("electricity-meter","abs-plastic","polycarbonate","🔌️appliances")
s.cut("""
crystal body base-case D|-.066 .066 -.106 .094 -.035 .059 .014 .15|-.066 .066 -.106 .094 -.035 .059 .018 .15|-.066 .066 -.106 .094 -.035 .059 .021 .15|-.066 .066 -.106 .094 -.035 .059 .025 .15
crystal body register V|-.058 .058 -.025 .087 -.059 -.026 .013 .19|-.058 .058 -.025 .087 -.059 -.026 .016 .19|-.058 .058 -.025 .087 -.059 -.026 .019 .19|-.058 .058 -.025 .087 -.059 -.026 .022 .19
crystal body digit-window C|-.044 .044 .038 .065 -.059 -.053 .006 .13|-.044 .044 .038 .065 -.059 -.053 .006 .13|-.044 .044 .038 .065 -.059 -.053 .006 .13|-.044 .044 .038 .065 -.059 -.053 .006 .13
crystal body terminal-cover H|-.061 .061 -.101 -.023 -.051 .039 .012 .2|-.061 .061 -.101 -.023 -.051 .039 .012 .2|-.061 .061 -.101 -.023 -.051 .039 .012 .2|-.061 .061 -.101 -.023 -.051 .039 .012 .2
crystal body hanger L|-.018 .024 .087 .106 -.012 .02 .004 .19|.018 .024 .087 .106 -.012 .02 .004 .19|-|-
turn disc disc O|1 .019 .038 .021 .042|1 .019 .038 .021 .042|1 .019 .038 .021 .042|1 .019 .038 .021 .042
""")
s.finish(["Sealed electricity meter with a visible rotating disc","Versiegelter Stromzähler mit sichtbarer Drehscheibe","Upper register above a tapered terminal shield","Oberes Zählwerk über verjüngter Klemmenhaube"],[["Chamfered register case","Gefastes Zählwerksgehäuse","Digit labels","Ziffernbeschriftung"],["Recessed counter window","Eingelassenes Zählerfenster","Terminal numbers","Klemmennummern"],["Shortened top flange","Verkürzter oberer Flansch","Hanging lug","Aufhängeöse"],["Broad terminal shield","Breiter Klemmenschutz","Terminal grooves","Klemmennuten"]])
