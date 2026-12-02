"""🖋️ Nine copper risers climb a glazed collector on its angular stand."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['anodised-aluminium', 'solar-glass', 'selective-absorber', 'copper', 'mineral-wool', 'galvanised-steel']
NOTES=text(*["Nine copper risers climb a glazed collector on its angular stand.","Neun Kupfersteigrohre folgen der geneigten Glasfläche auf dem Stahlbock."])
DECISIONS=bilingual_decisions([["Risers and folded tray edges","Steigrohre und Wannenfalze"],["Headers and glass on stand","Sammler und Glas auf Bock"],["Sloping collector and supports","Schrägfläche und Stützen"],["Collector plane and stand outline","Kollektorebene und Gestellkontur"]],["Nine copper risers climb a glazed collector on its angular stand.","Neun Kupfersteigrohre folgen der geneigten Glasfläche auf dem Stahlbock."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot-0 stand L x/8 5 -758,21,-419,21,21 780,21,-419,21,21
all upright-0 stand D y/8 5 -596,42,-419,24,24 -596,1182,-419,24,24
all brace-0 stand W x/8 5 -596,1182,-419,19,19 676,42,-419,19,19
all foot-2 stand L x/8 5 -758,21,419,21,21 780,21,419,21,21
all upright-2 stand D y/8 5 -596,42,419,24,24 -596,1182,419,24,24
all brace-2 stand W x/8 5 -596,1182,419,19,19 676,42,419,19,19
all tray housing W x/12 0 -847,1340,0,42,500 792,193,0,42,500
all glass glass L x/12 1 -805,1362,0,5,493 847,206,0,5,493
all edge-upper housing D z/8 0 -810,1383,-500,36,26 -810,1383,500,36,26
all edge-lower housing D z/8 0 810,237,-500,36,26 810,237,500,36,26
all riser-0 absorber D x/2 3 -770,1328,-415,9,9 771,250,-415,9,9
50/100 riser-1 absorber D x/2 3 -770,1328,-311,9,9 771,250,-311,9,9
all riser-2 absorber D x/2 3 -770,1328,-207,9,9 771,250,-207,9,9
50/100 riser-3 absorber D x/2 3 -770,1328,-103,9,9 771,250,-103,9,9
all riser-4 absorber D x/2 3 -770,1328,1,9,9 771,250,1,9,9
50/100 riser-5 absorber D x/2 3 -770,1328,105,9,9 771,250,105,9,9
all riser-6 absorber D x/2 3 -770,1328,209,9,9 771,250,209,9,9
50/100 riser-7 absorber D x/2 3 -770,1328,313,9,9 771,250,313,9,9
all riser-8 absorber D x/2 3 -770,1328,417,9,9 771,250,417,9,9
all in headers W z/2 3 784,264,-492,14,14 784,264,492,14,14
all out headers W z/2 3 -774,1370,-492,14,14 -774,1370,492,14,14
"""
def draw(a,s):
    plates(Kit("solar-thermal-collector",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("solar-thermal-collector",None,m),s,M,PLATES)
