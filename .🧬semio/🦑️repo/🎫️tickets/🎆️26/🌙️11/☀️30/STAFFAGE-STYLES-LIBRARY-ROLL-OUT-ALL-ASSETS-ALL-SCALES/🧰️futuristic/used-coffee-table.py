"""🪑 An upside-down coffee table rests on a felt-covered depot table."""
from plant_studio import Plant
s=Plant("used-coffee-table","veneered-chipboard","felt-blanket","🛋️furniture")
s.cut("""
crystal depot-table store-deck H@melamine-chipboard|-.4 .4 .697 .74 -.6 .6 .014 .13|-.4 .4 .692 .74 -.6 .6 .019 .16|-.4 .4 .684 .74 -.6 .6 .026 .19|-.4 .4 .673 .74 -.6 .6 .033 .22
crystal blanket felt V|-.36 .36 .74 .752 -.58 .58 .012 .13|-.36 .36 .74 .755 -.58 .58 .016 .16|-.36 .36 .74 .759 -.58 .58 .021 .19|-.36 .36 .74 .765 -.58 .58 .027 .22
crystal table upside-down C|-.30 .30 .752 .777 -.55 .55 .012 .13|-.30 .30 .752 .782 -.55 .55 .016 .16|-.30 .30 .752 .789 -.55 .55 .021 .19|-.30 .30 .752 .799 -.55 .55 .027 .22
crystal shelf lower-shelf L|-.26 .26 1.072 1.091 -.51 .51 .008 .13|-.26 .26 1.068 1.091 -.51 .51 .012 .16|-.26 .26 1.061 1.091 -.51 .51 .016 .19|-.26 .26 1.051 1.091 -.51 .51 .021 .22
crystal depot-table depot-ph D|-0.365 -0.315 0 .713 -0.561 -0.507 .012 .14|-0.365 -0.315 0 .717 -0.561 -0.507 .015 .17|-0.365 -0.315 0 .723 -0.561 -0.507 .019 .20|-0.365 -0.315 0 .731 -0.561 -0.507 .024 .23
crystal depot-table depot-pf D|-0.365 -0.315 0 .713 0.507 0.561 .012 .14|-0.365 -0.315 0 .717 0.507 0.561 .015 .17|-0.365 -0.315 0 .723 0.507 0.561 .019 .20|-0.365 -0.315 0 .731 0.507 0.561 .024 .23
crystal depot-table depot-sh D|0.315 0.365 0 .713 -0.561 -0.507 .012 .14|0.315 0.365 0 .717 -0.561 -0.507 .015 .17|0.315 0.365 0 .723 -0.561 -0.507 .019 .20|0.315 0.365 0 .731 -0.561 -0.507 .024 .23
crystal depot-table depot-sf D|0.315 0.365 0 .713 0.507 0.561 .012 .14|0.315 0.365 0 .717 0.507 0.561 .015 .17|0.315 0.365 0 .723 0.507 0.561 .019 .20|0.315 0.365 0 .731 0.507 0.561 .024 .23
crystal frame inverted-ph H@oak-solid|-0.27 -0.223 .775 1.202 -0.52 -0.468 .012 .14|-0.27 -0.223 .771 1.202 -0.52 -0.468 .015 .17|-0.27 -0.223 .765 1.202 -0.52 -0.468 .019 .20|-0.27 -0.223 .756 1.202 -0.52 -0.468 .025 .23
crystal frame inverted-pf H@oak-solid|-0.27 -0.223 .775 1.202 0.468 0.52 .012 .14|-0.27 -0.223 .771 1.202 0.468 0.52 .015 .17|-0.27 -0.223 .765 1.202 0.468 0.52 .019 .20|-0.27 -0.223 .756 1.202 0.468 0.52 .025 .23
crystal frame inverted-sh H@oak-solid|0.223 0.27 .775 1.202 -0.52 -0.468 .012 .14|0.223 0.27 .771 1.202 -0.52 -0.468 .015 .17|0.223 0.27 .765 1.202 -0.52 -0.468 .019 .20|0.223 0.27 .756 1.202 -0.52 -0.468 .025 .23
crystal frame inverted-sf H@oak-solid|0.223 0.27 .775 1.202 0.468 0.52 .012 .14|0.223 0.27 .771 1.202 0.468 0.52 .015 .17|0.223 0.27 .765 1.202 0.468 0.52 .019 .20|0.223 0.27 .756 1.202 0.468 0.52 .025 .23
""")
s.finish(["An upside-down coffee table rests on a felt-covered depot table.","Ein umgedrehter Couchtisch ruht auf einem mit Filz bedeckten Lagertisch.","The coffee table’s shelf hangs between the four upward-pointing legs.","Die Couchtischablage hängt zwischen vier aufwärts gerichteten Beinen."],[["Two tables and protective felt","Zwei Tische und Schutzfilz","Wear scratches","Kratzer"],["Shelf between inverted legs","Ablage zwischen umgedrehten Beinen","Glides","Gleiter"],["Layered tops and open supports","Geschichtete Platten und offene Stützen","Veneer","Furnier"],["Upright lower and inverted upper frame","Unteres Gestell und umgedrehtes Obergestell","Small joints","Kleine Verbindungen"]])
