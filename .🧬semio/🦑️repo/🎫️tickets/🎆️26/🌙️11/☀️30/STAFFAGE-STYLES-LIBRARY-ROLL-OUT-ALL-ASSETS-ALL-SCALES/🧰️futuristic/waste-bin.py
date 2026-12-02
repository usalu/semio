"""🧊 A broad hinged lid caps a tapered household waste bin."""
from plant_studio import Plant
s=Plant("waste-bin","hdpe-plastic","ldpe-film","🪑️objects")
s.cut("""
turn body shell H|1 0 .201 .029 .211 .082 .202 .23 .21 .87 .248 .924 .251 .952 .247|1 0 .201 .029 .211 .082 .202 .23 .21 .87 .248 .924 .251 .952 .248|1 0 .201 .029 .211 .082 .202 .23 .21 .87 .248 .924 .251 .952 .25|1 0 .201 .029 .211 .082 .202 .23 .21 .87 .248 .924 .251 .952 .256
turn body collar D|1 .919 .244 .932 .254 .964 .255 .979 .247|1 .919 .244 .932 .254 .964 .255 .979 .248|1 .919 .244 .932 .254 .964 .255 .979 .25|1 .919 .244 .932 .254 .964 .255 .979 .253
crystal body toe L|-.268 -.183 .023 .092 -.118 .118 .017 .18|-.268 -.183 .023 .092 -.118 .118 .022 .18|-.255 -.183 .023 .092 -.118 .118 .026 .18|-.256 -.183 .023 .092 -.118 .118 .031 .18
crystal lid lid O|-.255 .265 .952 1.017 -.250 .250 .050 .18|-.255 .265 .952 1.017 -.250 .250 .063 .18|-.255 .265 .952 1.012 -.250 .250 .076 .18|-.255 .265 .952 1.014 -.250 .250 .091 .18
crystal lid pull C|.146 .235 1.004 1.033 -.065 .065 .009 .18|.146 .235 1.004 1.033 -.065 .065 .012 .18|.146 .235 1.004 1.018 -.065 .065 .016 .18|.146 .235 1.004 1.020 -.065 .065 .019 .18
""")
s.finish(["A broad hinged lid caps a tapered household waste bin.","Ein breiter Klappdeckel schließt einen konischen Haushaltsabfalleimer.","A bright lifting tab stands forward of the heavy collar.","Eine helle Grifflasche sitzt vor dem kräftigen Rand."],[["Grip tab and rim","Grifflasche und Rand","Mould marks","Formmarken"],["Hinged lid","Klappdeckel","Hinge knuckles","Scharnierrollen"],["Tapered shell","Konische Hülle","Base ribs","Bodenrippen"],["Bin and lid","Eimer und Deckel","Plastic texture","Kunststoffstruktur"]])
