"""🖋️ The bare scroll housing sits in a slatted crate with its sooted blast tube."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pine', 'housing-alu', 'motor-steel', 'pump-alu', 'polyamide', 'flange-steel', 'ceramic-fibre', 'stainless-tube', 'head-steel', 'braided-hose', 'brass']
NOTES=text(*["The bare scroll housing sits in a slatted crate with its sooted blast tube.","Das offene Spiralgehäuse liegt mit verrußtem Flammrohr in einer Lattenkiste."])
DECISIONS=bilingual_decisions([["Hose caps and flange gasket","Schlauchkappen und Flanschdichtung"],["Braided tails and motor","Schlauchenden und Motor"],["Blast tube, scroll and crate","Flammrohr, Spirale und Kiste"],["Crated burner profile","Brennerprofil in Kiste"]],["The bare scroll housing sits in a slatted crate with its sooted blast tube.","Das offene Spiralgehäuse liegt mit verrußtem Flammrohr in einer Lattenkiste."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all floor-0 crate W y/12 0 310,0,-167.5,310,42.5 310,29,-167.5,310,42.5
all floor-1 crate W y/12 0 310,0,-57.5,310,42.5 310,29,-57.5,310,42.5
all floor-2 crate W y/12 0 310,0,52.5,310,42.5 310,29,52.5,310,42.5
all floor-3 crate W y/12 0 310,0,162.5,310,42.5 310,29,162.5,310,42.5
all slat-00 crate L y/12 0 310,34,-199,310,11 310,82,-199,310,11
all slat-01 crate L y/12 0 310,106,-199,310,11 310,154,-199,310,11
all end-0-25 crate W y/12 0 25,10,-199,14,10 25,170,-199,14,10
all end-0-595 crate W y/12 0 595,10,-199,14,10 595,170,-199,14,10
all slat-10 crate L y/12 0 310,34,199,310,11 310,82,199,310,11
all slat-11 crate L y/12 0 310,106,199,310,11 310,154,199,310,11
all end-1-25 crate W y/12 0 25,10,199,14,10 25,170,199,14,10
all end-1-595 crate W y/12 0 595,10,199,14,10 595,170,199,14,10
all scroll burner L z/3 1 215,220,-85,118,123 215,220,85,118,123
all throat burner W y/5 1 299.5,159,0,77.5,78 299.5,236,0,77.5,78
all motor burner D z/2 2 208,211,85,68,68 208,211,185,62,62
all flange burner W x/3 5 350,193,0,85,85 368,193,0,85,85
all tube burner W x/2 7 368,193,0,44.5,44.5 552,193,0,44.5,44.5
all soot burner K x/2 8 552,193,0,44.6,44.6 574,193,0,44.6,44.6
all solenoid burner D y/12 4 166.5,315,-46,22.5,29 166.5,366,-46,22.5,29
all hose-down-0 hoses D x/2 9 95,58,-152,7,7 160,114,-126,7,7
100 hose-tail-0 hoses D x/2 9 95,58,-152,7,7 240,48,-164,7,7
50 cap-0 hoses L y/12 10 242.5,42,-163.5,7.5,6.5 242.5,55,-163.5,7.5,6.5
all hose-down-1 hoses D x/2 9 110,58,-166,7,7 186,114,-126,7,7
100 hose-tail-1 hoses D x/2 9 110,58,-166,7,7 290,48,-145,7,7
50 cap-1 hoses L y/12 10 292.5,42,-144.5,7.5,6.5 292.5,55,-144.5,7.5,6.5
"""
def draw(a,s):
    plates(Kit("used-forced-draught-oil-burner",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-forced-draught-oil-burner",None,m),s,M,PLATES)
