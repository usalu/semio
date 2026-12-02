"""🖋️ Five tapered plastic crates have dark handholds and raised stacking lips."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['hdpe-crate']
NOTES=text(*["Five tapered plastic crates have dark handholds and raised stacking lips.","Fünf konische Kunststoffkisten haben dunkle Grifföffnungen und vorstehende Stapelränder."])
DECISIONS=bilingual_decisions([["Handholds, reinforcement ribs and foot bands.","Grifföffnungen, Verstärkungsrippen und Fußränder."],["Nested rims and handholds.","Schachtelränder und Griffe."],["Five separate tapered trays.","Fünf getrennte konische Kästen."],["Dark lips divide the stack.","Dunkle Stapelränder teilen den Stapel."]],["Five tapered plastic crates have dark handholds and raised stacking lips.","Fünf konische Kunststoffkisten haben dunkle Grifföffnungen und vorstehende Stapelränder."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base-0 crate-1 W y/12 0 0,0,0,264,166 0,15,0,264,166
all wall-00 crate-1 W y/11 0 0,11,-165,266,5 0,288,-192,292,5
all end-00 crate-1 W y/11 0 -263,11,0,5,166 -292,288,0,5,191
all lip-00 crate-1 K y/12 0 0,283,-193,299,7 0,300,-193,299,7
all end-lip-00 crate-1 K y/12 0 -293,283,0,7,195 -293,300,0,7,195
50/100/200 grip-00 crate-1 K y/12 0 0,227,-191,59,5 0,254,-191,59,5
50/100 rib-000 crate-1 W y/5 0 -180,22,-169,5,4 -194.4,259,-194,5,4
50 rib-001 crate-1 W y/5 0 -85,22,-169,5,4 -91.8,259,-194,5,4
50/100 rib-002 crate-1 W y/5 0 85,22,-169,5,4 91.8,259,-194,5,4
50 rib-003 crate-1 W y/5 0 180,22,-169,5,4 194.4,259,-194,5,4
all wall-01 crate-1 W y/11 0 0,11,165,266,5 0,288,192,292,5
all end-01 crate-1 W y/11 0 263,11,0,5,166 292,288,0,5,191
all lip-01 crate-1 K y/12 0 0,283,193,299,7 0,300,193,299,7
all end-lip-01 crate-1 K y/12 0 293,283,0,7,195 293,300,0,7,195
50/100/200 grip-01 crate-1 K y/12 0 0,227,191,59,5 0,254,191,59,5
50/100 rib-010 crate-1 W y/5 0 -180,22,169,5,4 -194.4,259,194,5,4
50 rib-011 crate-1 W y/5 0 -85,22,169,5,4 -91.8,259,194,5,4
50/100 rib-012 crate-1 W y/5 0 85,22,169,5,4 91.8,259,194,5,4
50 rib-013 crate-1 W y/5 0 180,22,169,5,4 194.4,259,194,5,4
all base-1 crate-2 W y/12 0 0,300,0,264,166 0,315,0,264,166
all wall-10 crate-2 W y/11 0 0,311,-165,266,5 0,588,-192,292,5
all end-10 crate-2 W y/11 0 -263,311,0,5,166 -292,588,0,5,191
all lip-10 crate-2 K y/12 0 0,583,-193,299,7 0,600,-193,299,7
all end-lip-10 crate-2 K y/12 0 -293,583,0,7,195 -293,600,0,7,195
50/100/200 grip-10 crate-2 K y/12 0 0,527,-191,59,5 0,554,-191,59,5
50/100 rib-100 crate-2 W y/5 0 -180,322,-169,5,4 -194.4,559,-194,5,4
50 rib-101 crate-2 W y/5 0 -85,322,-169,5,4 -91.8,559,-194,5,4
50/100 rib-102 crate-2 W y/5 0 85,322,-169,5,4 91.8,559,-194,5,4
50 rib-103 crate-2 W y/5 0 180,322,-169,5,4 194.4,559,-194,5,4
all wall-11 crate-2 W y/11 0 0,311,165,266,5 0,588,192,292,5
all end-11 crate-2 W y/11 0 263,311,0,5,166 292,588,0,5,191
all lip-11 crate-2 K y/12 0 0,583,193,299,7 0,600,193,299,7
all end-lip-11 crate-2 K y/12 0 293,583,0,7,195 293,600,0,7,195
50/100/200 grip-11 crate-2 K y/12 0 0,527,191,59,5 0,554,191,59,5
50/100 rib-110 crate-2 W y/5 0 -180,322,169,5,4 -194.4,559,194,5,4
50 rib-111 crate-2 W y/5 0 -85,322,169,5,4 -91.8,559,194,5,4
50/100 rib-112 crate-2 W y/5 0 85,322,169,5,4 91.8,559,194,5,4
50 rib-113 crate-2 W y/5 0 180,322,169,5,4 194.4,559,194,5,4
all base-2 crate-3 W y/12 0 0,600,0,264,166 0,615,0,264,166
all wall-20 crate-3 W y/11 0 0,611,-165,266,5 0,888,-192,292,5
all end-20 crate-3 W y/11 0 -263,611,0,5,166 -292,888,0,5,191
all lip-20 crate-3 K y/12 0 0,883,-193,299,7 0,900,-193,299,7
all end-lip-20 crate-3 K y/12 0 -293,883,0,7,195 -293,900,0,7,195
50/100/200 grip-20 crate-3 K y/12 0 0,827,-191,59,5 0,854,-191,59,5
50/100 rib-200 crate-3 W y/5 0 -180,622,-169,5,4 -194.4,859,-194,5,4
50 rib-201 crate-3 W y/5 0 -85,622,-169,5,4 -91.8,859,-194,5,4
50/100 rib-202 crate-3 W y/5 0 85,622,-169,5,4 91.8,859,-194,5,4
50 rib-203 crate-3 W y/5 0 180,622,-169,5,4 194.4,859,-194,5,4
all wall-21 crate-3 W y/11 0 0,611,165,266,5 0,888,192,292,5
all end-21 crate-3 W y/11 0 263,611,0,5,166 292,888,0,5,191
all lip-21 crate-3 K y/12 0 0,883,193,299,7 0,900,193,299,7
all end-lip-21 crate-3 K y/12 0 293,883,0,7,195 293,900,0,7,195
50/100/200 grip-21 crate-3 K y/12 0 0,827,191,59,5 0,854,191,59,5
50/100 rib-210 crate-3 W y/5 0 -180,622,169,5,4 -194.4,859,194,5,4
50 rib-211 crate-3 W y/5 0 -85,622,169,5,4 -91.8,859,194,5,4
50/100 rib-212 crate-3 W y/5 0 85,622,169,5,4 91.8,859,194,5,4
50 rib-213 crate-3 W y/5 0 180,622,169,5,4 194.4,859,194,5,4
all base-3 crate-4 W y/12 0 0,900,0,264,166 0,915,0,264,166
all wall-30 crate-4 W y/11 0 0,911,-165,266,5 0,1188,-192,292,5
all end-30 crate-4 W y/11 0 -263,911,0,5,166 -292,1188,0,5,191
all lip-30 crate-4 K y/12 0 0,1183,-193,299,7 0,1200,-193,299,7
all end-lip-30 crate-4 K y/12 0 -293,1183,0,7,195 -293,1200,0,7,195
50/100/200 grip-30 crate-4 K y/12 0 0,1127,-191,59,5 0,1154,-191,59,5
50/100 rib-300 crate-4 W y/5 0 -180,922,-169,5,4 -194.4,1159,-194,5,4
50 rib-301 crate-4 W y/5 0 -85,922,-169,5,4 -91.8,1159,-194,5,4
50/100 rib-302 crate-4 W y/5 0 85,922,-169,5,4 91.8,1159,-194,5,4
50 rib-303 crate-4 W y/5 0 180,922,-169,5,4 194.4,1159,-194,5,4
all wall-31 crate-4 W y/11 0 0,911,165,266,5 0,1188,192,292,5
all end-31 crate-4 W y/11 0 263,911,0,5,166 292,1188,0,5,191
all lip-31 crate-4 K y/12 0 0,1183,193,299,7 0,1200,193,299,7
all end-lip-31 crate-4 K y/12 0 293,1183,0,7,195 293,1200,0,7,195
50/100/200 grip-31 crate-4 K y/12 0 0,1127,191,59,5 0,1154,191,59,5
50/100 rib-310 crate-4 W y/5 0 -180,922,169,5,4 -194.4,1159,194,5,4
50 rib-311 crate-4 W y/5 0 -85,922,169,5,4 -91.8,1159,194,5,4
50/100 rib-312 crate-4 W y/5 0 85,922,169,5,4 91.8,1159,194,5,4
50 rib-313 crate-4 W y/5 0 180,922,169,5,4 194.4,1159,194,5,4
all base-4 crate-5 W y/12 0 0,1200,0,264,166 0,1215,0,264,166
all wall-40 crate-5 W y/11 0 0,1211,-165,266,5 0,1488,-192,292,5
all end-40 crate-5 W y/11 0 -263,1211,0,5,166 -292,1488,0,5,191
all lip-40 crate-5 K y/12 0 0,1483,-193,299,7 0,1500,-193,299,7
all end-lip-40 crate-5 K y/12 0 -293,1483,0,7,195 -293,1500,0,7,195
50/100/200 grip-40 crate-5 K y/12 0 0,1427,-191,59,5 0,1454,-191,59,5
50/100 rib-400 crate-5 W y/5 0 -180,1222,-169,5,4 -194.4,1459,-194,5,4
50 rib-401 crate-5 W y/5 0 -85,1222,-169,5,4 -91.8,1459,-194,5,4
50/100 rib-402 crate-5 W y/5 0 85,1222,-169,5,4 91.8,1459,-194,5,4
50 rib-403 crate-5 W y/5 0 180,1222,-169,5,4 194.4,1459,-194,5,4
all wall-41 crate-5 W y/11 0 0,1211,165,266,5 0,1488,192,292,5
all end-41 crate-5 W y/11 0 263,1211,0,5,166 292,1488,0,5,191
all lip-41 crate-5 K y/12 0 0,1483,193,299,7 0,1500,193,299,7
all end-lip-41 crate-5 K y/12 0 293,1483,0,7,195 293,1500,0,7,195
50/100/200 grip-41 crate-5 K y/12 0 0,1427,191,59,5 0,1454,191,59,5
50/100 rib-410 crate-5 W y/5 0 -180,1222,169,5,4 -194.4,1459,194,5,4
50 rib-411 crate-5 W y/5 0 -85,1222,169,5,4 -91.8,1459,194,5,4
50/100 rib-412 crate-5 W y/5 0 85,1222,169,5,4 91.8,1459,194,5,4
50 rib-413 crate-5 W y/5 0 180,1222,169,5,4 194.4,1459,194,5,4
"""
def draw(a,s):
    plates(Kit("storage-crate-stack",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("storage-crate-stack",None,m),s,M,PLATES)
