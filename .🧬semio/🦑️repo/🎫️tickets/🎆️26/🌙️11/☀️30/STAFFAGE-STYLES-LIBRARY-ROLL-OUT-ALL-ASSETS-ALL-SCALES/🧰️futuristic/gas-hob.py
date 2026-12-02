"""🧊 Single gas hob with a diagonal pan support"""
from plant_studio import Plant
s=Plant("gas-hob","steel-enamel","brass","🔌️appliances")
s.cut("""
crystal hob enamel H|-0.15 .15 0 .066 -.236 .26 .013 .12|-0.15 .15 0 .066 -.236 .26 .017 .12|-0.15 .15 0 .066 -.236 .26 .022 .12|-0.15 .15 0 .066 -.236 .26 .03 .12
crystal burner crown D|-.047 .047 .064 .086 -.017 .077 .015 .2|-.047 .047 .064 .086 -.017 .077 .018 .2|-.047 .047 .064 .086 -.017 .077 .02 .2|-.047 .047 .064 .086 -.017 .077 .022 .2
crystal flame-body blue-flame C|-.061 .061 .07 .097 -.031 .091 .023 .22|-.061 .061 .07 .097 -.031 .091 .027 .22|-.061 .061 .07 .097 -.031 .091 .03 .22|-.061 .061 .07 .097 -.031 .091 .034 .22
slab trivet left-rest D@cast-iron|.001 .048 -.135 -.105 -.115 -.1 -.056 -.035 -.039 -.015 -.051 .001 -.075 -.018|.001 .048 -.135 -.105 -.115 -.1 -.056 -.035 -.039 -.015 -.051 .001 -.075 -.018|.001 .048 -.135 -.105 -.115 -.1 -.056 -.035 -.039 -.015 -.051 .001 -.075 -.018|.001 .048 -.135 -.105 -.115 -.1 -.056 -.035 -.039 -.015 -.051 .001 -.075 -.018
slab trivet right-rest D@cast-iron|.001 .048 .135 .165 .115 .162 .056 .095 .039 .075 .051 .058 .075 .078|.001 .048 .135 .165 .115 .162 .056 .095 .039 .075 .051 .058 .075 .078|.001 .048 .135 .165 .115 .162 .056 .095 .039 .075 .051 .058 .075 .078|.001 .048 .135 .165 .115 .162 .056 .095 .039 .075 .051 .058 .075 .078
slab trivet cross-rest L@cast-iron|.001 .043 -.093 .14 -.113 .133 .089 -.09 .112 -.083|.001 .043 -.093 .14 -.113 .133 .089 -.09 .112 -.083|.001 .043 -.093 .14 -.113 .133 .089 -.09 .112 -.083|.001 .043 -.093 .14 -.113 .133 .089 -.09 .112 -.083
crystal knob knob L@bakelite|.085 .125 .011 .051 -.26 -.234 .008 .18|.085 .125 .011 .051 -.26 -.234 .008 .18|.085 .125 .011 .051 -.26 -.234 .008 .18|.085 .125 .011 .051 -.26 -.234 .008 .18
""")
s.finish(["Single gas hob with a diagonal pan support","Einflammiges Gasfeld mit diagonalem Topfträger","Low enamel tray surrounds a raised luminous burner crown","Niedrige Emailwanne um einen erhöhten leuchtenden Brennerkranz"],[["Separate support arms","Getrennte Tragarme","Flame ports","Flammenöffnungen"],["Broad enamel bevel","Breite Emailfase","Firing legend","Zündmarkierung"],["Chamfered burner cap","Gefaster Brennerdeckel","Surface marks","Oberflächenmarken"],["Octagonal raised crown","Achteckiger erhöhter Kranz","Fine casting ridges","Feine Gussrippen"]])
