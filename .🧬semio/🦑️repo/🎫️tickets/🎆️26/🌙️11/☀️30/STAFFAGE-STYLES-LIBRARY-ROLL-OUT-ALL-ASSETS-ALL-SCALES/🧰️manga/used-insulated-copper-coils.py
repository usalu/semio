"""🖋️ A hand-wound double refrigerant line opens along its segmented rig."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['elastomer-foam', 'copper-tube', 'copper-oxidised', 'pallet-spruce']
NOTES=text(*["A hand-wound double refrigerant line opens along its segmented rig.","Eine handgewickelte Doppelleitung öffnet sich entlang der Gelenkkette."])
DECISIONS=bilingual_decisions([["Separate insulated lines and copper tails","Einzelne Dämmleitungen und Kupferenden"],["Twin hoses on the timber cradle","Doppelschlauch auf Holzauflage"],["Curled twin-line outline","Gewundene Doppelleitung"],["Coil eye and pallet","Wicklungsauge und Palette"]],["A hand-wound double refrigerant line opens along its segmented rig.","Eine handgewickelte Doppelleitung öffnet sich entlang der Gelenkkette."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all skid-0 pallet L y/12 3 400,0,-250,400,41 400,88,-250,400,41
all skid-1 pallet L y/12 3 400,0,-2,400,41 400,88,-2,400,41
all skid-2 pallet L y/12 3 400,0,246,400,41 400,88,246,400,41
all batten-0 pallet W y/12 3 80,88,0,80,300 80,144,0,80,300
all batten-1 pallet W y/12 3 292,88,0,80,300 292,144,0,80,300
all batten-2 pallet W y/12 3 504,88,0,80,300 504,144,0,80,300
all batten-3 pallet W y/12 3 716,88,0,80,300 716,144,0,80,300
all foam-0-0 seg-00 D x/2 0 335,162,-15,16,16 465,162,-15,16,16
all foam-0-1 seg-00 L x/2 0 335,162,14,15,15 465,162,14,15,15
50 copper-0 seg-00 W x/2 1 335,162,0,4,4 350,165,0,4,4
all foam-1-0 seg-01 D x/2 0 465,162,-15,16,16 586,210,-15,16,16
all foam-1-1 seg-01 L x/2 0 465,162,14,15,15 586,210,14,15,15
all foam-2-0 seg-02 D x/2 0 586,210,-15,16,16 680,299,-15,16,16
all foam-2-1 seg-02 L x/2 0 586,210,14,15,15 680,299,14,15,15
all foam-3-0 seg-03 D y/2 0 680,299,-15,16,16 735,417,-15,16,16
all foam-3-1 seg-03 L y/2 0 680,299,14,15,15 735,417,14,15,15
all foam-4-0 seg-04 D y/2 0 735,417,-15,16,16 741,547,-15,16,16
all foam-4-1 seg-04 L y/2 0 735,417,14,15,15 741,547,14,15,15
all foam-5-0 seg-05 D y/2 0 741,547,-15,16,16 697,669,-15,16,16
all foam-5-1 seg-05 L y/2 0 741,547,14,15,15 697,669,14,15,15
all foam-6-0 seg-06 D y/2 0 697,669,-15,16,16 610,765,-15,16,16
all foam-6-1 seg-06 L y/2 0 697,669,14,15,15 610,765,14,15,15
all foam-7-0 seg-07 D x/2 0 492,821,-15,16,16 610,765,-15,16,16
all foam-7-1 seg-07 L x/2 0 492,821,14,15,15 610,765,14,15,15
all foam-8-0 seg-08 D x/2 0 362,825,-15,16,16 492,821,-15,16,16
all foam-8-1 seg-08 L x/2 0 362,825,14,15,15 492,821,14,15,15
all foam-9-0 seg-09 D x/2 0 240,779,-15,16,16 362,825,-15,16,16
all foam-9-1 seg-09 L x/2 0 240,779,14,15,15 362,825,14,15,15
all foam-10-0 seg-10 D x/2 0 147,688,-15,16,16 240,779,-15,16,16
all foam-10-1 seg-10 L x/2 0 147,688,14,15,15 240,779,14,15,15
all foam-11-0 seg-11 D y/2 0 98,568,-15,16,16 147,688,-15,16,16
all foam-11-1 seg-11 L y/2 0 98,568,14,15,15 147,688,14,15,15
all foam-12-0 seg-12 D y/2 0 102,438,-15,16,16 98,568,-15,16,16
all foam-12-1 seg-12 L y/2 0 102,438,14,15,15 98,568,14,15,15
all foam-13-0 seg-13 D y/2 0 158,321,-15,16,16 102,438,-15,16,16
all foam-13-1 seg-13 L y/2 0 158,321,14,15,15 102,438,14,15,15
all foam-14-0 seg-14 D x/2 0 158,321,-15,16,16 258,237,-15,16,16
all foam-14-1 seg-14 L x/2 0 158,321,14,15,15 258,237,14,15,15
all foam-15-0 seg-15 D x/2 0 258,237,-15,16,16 383,202,-15,16,16
all foam-15-1 seg-15 L x/2 0 258,237,14,15,15 383,202,14,15,15
all foam-16-0 seg-16 D x/2 0 383,202,-15,16,16 511,223,-15,16,16
all foam-16-1 seg-16 L x/2 0 383,202,14,15,15 511,223,14,15,15
all foam-17-0 seg-17 D x/2 0 511,223,-15,16,16 619,296,-15,16,16
all foam-17-1 seg-17 L x/2 0 511,223,14,15,15 619,296,14,15,15
all foam-18-0 seg-18 D y/2 0 619,296,-15,16,16 685,408,-15,16,16
all foam-18-1 seg-18 L y/2 0 619,296,14,15,15 685,408,14,15,15
all foam-19-0 seg-19 D y/2 0 685,408,-15,16,16 696,538,-15,16,16
all foam-19-1 seg-19 L y/2 0 685,408,14,15,15 696,538,14,15,15
all foam-20-0 seg-20 D y/2 0 696,538,-15,16,16 649,659,-15,16,16
all foam-20-1 seg-20 L y/2 0 696,538,14,15,15 649,659,14,15,15
all foam-21-0 seg-21 D x/2 0 553,747,-15,16,16 649,659,-15,16,16
all foam-21-1 seg-21 L x/2 0 553,747,14,15,15 649,659,14,15,15
all foam-22-0 seg-22 D x/2 0 428,783,-15,16,16 553,747,-15,16,16
all foam-22-1 seg-22 L x/2 0 428,783,14,15,15 553,747,14,15,15
all foam-23-0 seg-23 D x/2 0 301,759,-15,16,16 428,783,-15,16,16
all foam-23-1 seg-23 L x/2 0 301,759,14,15,15 428,783,14,15,15
all foam-24-0 seg-24 D x/2 0 198,679,-15,16,16 301,759,-15,16,16
all foam-24-1 seg-24 L x/2 0 198,679,14,15,15 301,759,14,15,15
all foam-25-0 seg-25 D y/2 0 144,561,-15,16,16 198,679,-15,16,16
all foam-25-1 seg-25 L y/2 0 144,561,14,15,15 198,679,14,15,15
all foam-26-0 seg-26 D y/2 0 152,431,-15,16,16 144,561,-15,16,16
all foam-26-1 seg-26 L y/2 0 152,431,14,15,15 144,561,14,15,15
all foam-27-0 seg-27 D y/2 0 220,321,-15,16,16 152,431,-15,16,16
all foam-27-1 seg-27 L y/2 0 220,321,14,15,15 152,431,14,15,15
all foam-28-0 seg-28 D x/2 0 220,321,-15,16,16 333,257,-15,16,16
all foam-28-1 seg-28 L x/2 0 220,321,14,15,15 333,257,14,15,15
all foam-29-0 seg-29 D x/2 0 333,257,-15,16,16 463,255,-15,16,16
all foam-29-1 seg-29 L x/2 0 333,257,14,15,15 463,255,14,15,15
all foam-30-0 seg-30 D x/2 0 463,255,-15,16,16 576,319,-15,16,16
all foam-30-1 seg-30 L x/2 0 463,255,14,15,15 576,319,14,15,15
all foam-31-0 seg-31 D y/2 0 576,319,-15,16,16 643,430,-15,16,16
all foam-31-1 seg-31 L y/2 0 576,319,14,15,15 643,430,14,15,15
all foam-32-0 seg-32 D y/2 0 643,430,-15,16,16 644,560,-15,16,16
all foam-32-1 seg-32 L y/2 0 643,430,14,15,15 644,560,14,15,15
all foam-33-0 seg-33 D y/2 0 644,560,-15,16,16 578,672,-15,16,16
all foam-33-1 seg-33 L y/2 0 644,560,14,15,15 578,672,14,15,15
all foam-34-0 seg-34 D x/2 0 463,733,-15,16,16 578,672,-15,16,16
all foam-34-1 seg-34 L x/2 0 463,733,14,15,15 578,672,14,15,15
all foam-35-0 seg-35 D x/2 0 333,723,-15,16,16 463,733,-15,16,16
all foam-35-1 seg-35 L x/2 0 333,723,14,15,15 463,733,14,15,15
all foam-36-0 seg-36 D x/2 0 229,645,-15,16,16 333,723,-15,16,16
all foam-36-1 seg-36 L x/2 0 229,645,14,15,15 333,723,14,15,15
all foam-37-0 seg-37 D y/2 0 186,523,-15,16,16 229,645,-15,16,16
all foam-37-1 seg-37 L y/2 0 186,523,14,15,15 229,645,14,15,15
all foam-38-0 seg-38 D y/2 0 190,397,-15,16,16 186,523,-15,16,16
all foam-38-1 seg-38 L y/2 0 190,397,14,15,15 186,523,14,15,15
50 copper-38 seg-38 W x/2 1 186,523,0,4,4 201,526,0,4,4
"""
def draw(a,s):
    plates(Kit("used-insulated-copper-coils",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-insulated-copper-coils",None,m),s,M,PLATES)
