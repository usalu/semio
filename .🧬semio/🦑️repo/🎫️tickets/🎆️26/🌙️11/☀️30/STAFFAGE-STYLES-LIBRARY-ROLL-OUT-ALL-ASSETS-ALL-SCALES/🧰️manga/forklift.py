"""🖋️ A compact counterbalanced forklift carries palletized goods on a nested mast."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint', 'steel', 'rubber', 'cast-iron', 'battery-case', 'drive-electronics', 'hydraulic', 'wood', 'goods', 'interior']
NOTES=text(*["A compact counterbalanced forklift carries palletized goods on a nested mast.","Ein kompakter Gegengewichtsstapler trägt eine Palettenlast am Hubmast."])
DECISIONS=bilingual_decisions([["Mast channels, wheel hubs and driver seat","Mastprofile, Naben und Fahrersitz"],["Guard, duplex mast and fork carriage","Schutzdach, Hubmast und Gabelträger"],["Balanced body and pallet load","Gegengewicht und Palettenlast"],["Four-wheel truck and load silhouette","Radfahrzeug mit Lastkontur"]],["A compact counterbalanced forklift carries palletized goods on a nested mast.","Ein kompakter Gegengewichtsstapler trägt eine Palettenlast am Hubmast."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all counterweight counterweight W x/5 3 -2032,600,0,335,436 -1780,622,0,421,565 -1220,680,0,360,567
all chassis chassis L y/12 0 -694,290,0,846,577 -694,775,0,846,577
all battery battery D y/12 4 -680.5,400,0,449.5,515 -680.5,850,0,449.5,515
all seat chassis D y/5 9 -883,880,0,217,292 -883,975,0,217,292
all back chassis D y/2 9 -1055,960,0,97,97 -1170,1320,0,97,97
all rear-post-0 chassis D y/2 1 -1530,825,-516,34,34 -1610,2100,-516,34,34
all front-post-0 chassis D y/2 1 -230,804,-516,32,32 -200,2098,-516,32,32
all outer-0 mast-outer L y/12 1 150,300,-516,51,38 150,2325,-516,51,38
all inner-0 mast-inner D y/12 1 224.5,169,-516,34.5,26 224.5,2210,-516,34.5,26
all tine-0 forks D y/12 1 1000,54,-281,575,47 1000,81,-281,575,47
all heel-0 forks D y/2 1 429,69,-281,37,37 429,489,-281,37,37
all tyre-f0 wheel-f K z/2 2 0,296,-475,296,296 0,296,-598,296,296
all hub-f0 wheel-f W z/2 3 0,296,-598,127.28,127.28 0,296,-600,127.28,127.28
all tyre-r0 wheel-r K z/2 2 -1720,228,-475,228,228 -1720,228,-598,228,228
all hub-r0 wheel-r W z/2 3 -1720,228,-598,98.04,98.04 -1720,228,-600,98.04,98.04
all rear-post-2 chassis D y/2 1 -1530,825,516,34,34 -1610,2100,516,34,34
all front-post-2 chassis D y/2 1 -230,804,516,32,32 -200,2098,516,32,32
all outer-2 mast-outer L y/12 1 150,300,516,51,38 150,2325,516,51,38
all inner-2 mast-inner D y/12 1 224.5,169,516,34.5,26 224.5,2210,516,34.5,26
all tine-2 forks D y/12 1 1000,54,281,575,47 1000,81,281,575,47
all heel-2 forks D y/2 1 429,69,281,37,37 429,489,281,37,37
all tyre-f2 wheel-f K z/2 2 0,296,475,296,296 0,296,598,296,296
all hub-f2 wheel-f W z/2 3 0,296,598,127.28,127.28 0,296,600,127.28,127.28
all tyre-r2 wheel-r K z/2 2 -1720,228,475,228,228 -1720,228,598,228,228
all hub-r2 wheel-r W z/2 3 -1720,228,598,98.04,98.04 -1720,228,600,98.04,98.04
all guard chassis W y/12 0 -901,2097,0,779,590 -901,2150,0,779,590
all backrest carriage L y/12 1 354,199,0,33,525 354,1120,0,33,525
all pallet-block-0 pallet L y/12 7 1030,0,-333,600,45 1030,100,-333,600,45
all pallet-block-1 pallet L y/12 7 1030,0,7,600,45 1030,100,7,600,45
all pallet-block-2 pallet L y/12 7 1030,0,347,600,45 1030,100,347,600,45
all deck pallet W y/12 7 1030,100,0,600,400 1030,144,0,600,400
all goods pallet L y/12 8 1033,144,0,577,392 1033,1077,0,577,392
50 band-0 pallet K y/12 8 661,1075,0,7,393 661,1079,0,7,393
50 band-1 pallet K y/12 8 1231,1075,0,7,393 1231,1079,0,7,393
"""
def draw(a,s):
    plates(Kit("forklift",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("forklift",None,m),s,M,PLATES)
