"""🧊 Hinged clamshell computer with a broad glass panel"""
from plant_studio import Plant
s=Plant("laptop","alu-anodised","display-glass","🔌️appliances")
s.cut("""
crystal base keyboard-base H|-.109 .109 .002 .012 -.156 .157 .003 .13|-.109 .109 .002 .012 -.156 .157 .004 .13|-.109 .109 .002 .012 -.156 .157 .005 .13|-.109 .109 .002 .012 -.156 .157 .006 .13
crystal base key-bed D|-.083 .029 .011 .013 -.132 .132 .001 .18|-.083 .029 .011 .013 -.132 .132 .001 .18|-.083 .029 .011 .013 -.132 .132 .001 .18|-.083 .029 .011 .013 -.132 .132 .001 .18
crystal base trackpad O|.041 .087 .011 .013 -.035 .035 .0006 .15|.041 .087 .011 .013 -.035 .035 .0006 .15|.041 .087 .011 .013 -.035 .035 .0006 .15|.041 .087 .011 .013 -.035 .035 .0006 .15
crystal lid hinged-back L|-.109 .109 .014 .019 -.156 .157 .001 .13|-.109 .109 .014 .019 -.156 .157 .0015 .13|-.109 .109 .014 .019 -.156 .157 .002 .13|-.109 .109 .014 .019 -.156 .157 .0021 .13
crystal lid screen V|-.098 .101 .01 .015 -.145 .145 .0011 .15|-.098 .101 .01 .015 -.145 .145 .0011 .15|-.098 .101 .01 .015 -.145 .145 .0011 .15|-.098 .101 .01 .015 -.145 .145 .0011 .15
crystal base hinge D@hinge-steel|-.108 -.096 .008 .017 -.113 .113 .002 .18|-.108 -.096 .008 .017 -.113 .113 .002 .18|-.108 -.096 .008 .017 -.113 .113 .002 .18|-.108 -.096 .008 .017 -.113 .113 .002 .18
""")
s.finish(["Hinged clamshell computer with a broad glass panel","Klapprechner mit breiter Glasfläche","Thin keyboard slab turns around the rear display hinge","Dünne Tastaturplatte trifft am rückseitigen Displayscharnier an"],[["Inset keyboard and trackpad","Eingesetzte Tastatur und Tastfeld","Legends","Tastenlegenden"],["Flat glass plane","Flache Glasebene","Key gaps","Tastenfugen"],["Wider case corners","Breitere Gehäusekanten","Cable sockets","Kabelbuchsen"],["Broad folded display","Breites Klappdisplay","Hinge grooves","Scharniernuten"]])
