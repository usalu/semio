"""🧊 Ventilation heat exchanger with twin crown ports"""
from plant_studio import Plant
s=Plant("mvhr-unit","painted-steel","polycarbonate","🔌️appliances")
s.cut("""
crystal casing recuperator-case H|-.3 .3 0 .6 -.15 .15 .025 .15|-.3 .3 0 .6 -.15 .15 .035 .15|-.3 .3 0 .6 -.15 .15 .045 .15|-.3 .3 0 .6 -.15 .15 .057 .15
crystal casing service-hatch L|-.253 .248 .047 .54 -.151 -.14 .032 .18|-.253 .248 .047 .54 -.151 -.14 .032 .18|-.253 .248 .047 .54 -.151 -.14 .032 .18|-.253 .248 .047 .54 -.151 -.14 .032 .18
sail casing flow-line C|-.156 -.146 -.19 .199 -.108 .26 .072 .26 .155 .34 .183 .34 .092 .238 -.098 .238 -.167 .18|-.151 -.146 -.19 .199 -.108 .26 .072 .26 .155 .34 .183 .34 .092 .238 -.098 .238 -.167 .18|-.151 -.146 -.19 .199 -.108 .26 .072 .26 .155 .34 .183 .34 .092 .238 -.098 .238 -.167 .18|-.151 -.146 -.19 .199 -.108 .26 .072 .26 .155 .34 .183 .34 .092 .238 -.098 .238 -.167 .18
crystal spigots supply D|-.282 -.095 .597 .662 -.124 .063 .019 .23|-.282 -.095 .597 .662 -.124 .063 .019 .23|-.282 -.095 .597 .662 -.124 .063 .019 .23|-.282 -.095 .597 .662 -.124 .063 .019 .23
crystal spigots extract L|.095 .282 .597 .662 -.063 .127 .019 .23|.095 .282 .597 .662 -.063 .127 .019 .23|.095 .282 .597 .662 -.063 .127 .019 .23|.095 .282 .597 .662 -.063 .127 .019 .23
facet impeller impeller-blade O|-.017 .01 -.087 -.025 -.062 -.067 -.022 -.041 .087 .028 .056 .069 .017 .045|-.017 .01 -.087 -.025 -.062 -.067 -.022 -.041 .087 .028 .056 .069 .017 .045|-.017 .01 -.087 -.025 -.062 -.067 -.022 -.041 .087 .028 .056 .069 .017 .045|-.017 .01 -.087 -.025 -.062 -.067 -.022 -.041 .087 .028 .056 .069 .017 .045
""")
s.finish(["Ventilation heat exchanger with twin crown ports","Lüftungswärmetauscher mit zwei Kopfstutzen","A broad upright service hatch below offset air connections","Breite aufrechte Wartungstür unter versetzten Luftanschlüssen"],[["Raised airflow indicator","Erhöhte Luftstromanzeige","Filter markings","Filtermarken"],["Flush flow stripe","Bündiger Strömungsstreifen","Hatch screws","Türschrauben"],["Chamfered twin ports","Gefaste Doppelstutzen","Service labels","Wartungsschilder"],["Deep case bevels","Tiefe Gehäusefasen","Port seams","Stutzenfugen"]])
