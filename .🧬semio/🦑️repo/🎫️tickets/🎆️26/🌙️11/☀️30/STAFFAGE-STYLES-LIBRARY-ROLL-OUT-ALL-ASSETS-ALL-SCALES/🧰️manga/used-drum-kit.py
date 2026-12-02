"""🖋️ Five cased drums sit on a wheeled deck beside folded stands, throne and bronze cymbals."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pe-case', 'plywood', 'steel-powder', 'tpr-wheel', 'chrome-steel', 'alu-cast', 'rubber', 'felt', 'vinyl-seat', 'bronze-b20', 'birch-ply', 'carpet', 'pet-head']
NOTES=text(*["Five cased drums sit on a wheeled deck beside folded stands, throne and bronze cymbals.","Fünf Trommeln stehen in Koffern auf einem Rollwagen neben Stativen, Hocker und Becken."])
DECISIONS=bilingual_decisions([["Lugs, hoops, case seams and foot pedals.","Spannböcke, Reifen, Koffernähte und Pedale."],["Drum hoops, wheel forks and stand hardware.","Spannreifen, Radgabeln und Stativbeschläge."],["Case stacks and independent cymbal hardware.","Kofferstapel und getrenntes Beckenstativ."],["Trolley, stacked drums and cymbal cones.","Wagen, Trommelstapel und Beckenkegel."]],["Five cased drums sit on a wheeled deck beside folded stands, throne and bronze cymbals.","Fünf Trommeln stehen in Koffern auf einem Rollwagen neben Stativen, Hocker und Becken."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rug rug W y/12 11 275,0,-340,935,860 275,6,-340,935,860
all deck trolley W y/12 1 -50,126,910,625,315 -50,194,910,625,315
all wheelfront684 trolley-wheels-front K z/2 3 430,63,668,63,63 430,63,700,63,63
50/100 forkfront684 trolley-wheels-front W y/12 4 430,61,666,26,5 430,148,666,26,5
all wheelfront1136 trolley-wheels-front K z/2 3 430,63,1120,63,63 430,63,1152,63,63
50/100 forkfront1136 trolley-wheels-front W y/12 4 430,61,1118,26,5 430,148,1118,26,5
all wheelrear684 trolley-wheels-rear K z/2 3 -530,63,668,63,63 -530,63,700,63,63
50/100 forkrear684 trolley-wheels-rear W y/12 4 -530,61,666,26,5 -530,148,666,26,5
all wheelrear1136 trolley-wheels-rear K z/2 3 -530,63,1120,63,63 -530,63,1152,63,63
50/100 forkrear1136 trolley-wheels-rear W y/12 4 -530,61,1118,26,5 -530,148,1118,26,5
all case-kick case-kick W y/2 0 215,195,910,341,341 215,207,910,350,350 215,732,910,350,350 215,744,910,343,343
all seam-kick case-kick K y/2 0 215,697,910,352,352 215,708,910,352,352
all shell-kick kick W y/2 10 215,205,910,279,279 215,730,910,279,279
all ring-kick205 kick K y/2 4 215,205,910,282,282 215,211,910,282,282
all ring-kick730 kick K y/2 4 215,730,910,282,282 215,736,910,282,282
all head-kick kick W y/2 12 215,734,910,276,276 215,738,910,276,276
50/100 lug-kick0 kick K y/2 4 494,217,910,4,4 494,721,910,4,4
50/100 lug-kick1 kick K y/2 4 354.5,217,1151.621,4,4 354.5,721,1151.621,4,4
50/100 lug-kick2 kick K y/2 4 75.5,217,1151.621,4,4 75.5,721,1151.621,4,4
50/100 lug-kick3 kick K y/2 4 -64,217,910,4,4 -64,721,910,4,4
50/100 lug-kick4 kick K y/2 4 75.5,217,668.379,4,4 75.5,721,668.379,4,4
50/100 lug-kick5 kick K y/2 4 354.5,217,668.379,4,4 354.5,721,668.379,4,4
all case-floor case-floor W y/2 0 -385,195,910,215,215 -385,207,910,224,224 -385,622,910,224,224 -385,634,910,217,217
all seam-floor case-floor K y/2 0 -385,587,910,226,226 -385,598,910,226,226
all shell-floor floor-tom W y/2 10 -385,205,910,203,203 -385,620,910,203,203
all ring-floor205 floor-tom K y/2 4 -385,205,910,206,206 -385,211,910,206,206
all ring-floor620 floor-tom K y/2 4 -385,620,910,206,206 -385,626,910,206,206
all head-floor floor-tom W y/2 12 -385,624,910,200,200 -385,628,910,200,200
50/100 lug-floor0 floor-tom K y/2 4 -182,217,910,4,4 -182,611,910,4,4
50/100 lug-floor1 floor-tom K y/2 4 -283.5,217,1085.803,4,4 -283.5,611,1085.803,4,4
50/100 lug-floor2 floor-tom K y/2 4 -486.5,217,1085.803,4,4 -486.5,611,1085.803,4,4
50/100 lug-floor3 floor-tom K y/2 4 -588,217,910,4,4 -588,611,910,4,4
50/100 lug-floor4 floor-tom K y/2 4 -486.5,217,734.197,4,4 -486.5,611,734.197,4,4
50/100 lug-floor5 floor-tom K y/2 4 -283.5,217,734.197,4,4 -283.5,611,734.197,4,4
all case-tom12 case-tom12 W y/2 0 215,745,910,173,173 215,757,910,182,182 215,1001,910,182,182 215,1013,910,175,175
all seam-tom12 case-tom12 K y/2 0 215,966,910,184,184 215,977,910,184,184
all shell-tom12 tom12 W y/2 10 215,755,910,152,152 215,999,910,152,152
all ring-tom12755 tom12 K y/2 4 215,755,910,155,155 215,761,910,155,155
all ring-tom12999 tom12 K y/2 4 215,999,910,155,155 215,1005,910,155,155
all head-tom12 tom12 W y/2 12 215,1003,910,149,149 215,1007,910,149,149
50/100 lug-tom120 tom12 K y/2 4 367,767,910,4,4 367,990,910,4,4
50/100 lug-tom121 tom12 K y/2 4 291,767,1041.636,4,4 291,990,1041.636,4,4
50/100 lug-tom122 tom12 K y/2 4 139,767,1041.636,4,4 139,990,1041.636,4,4
50/100 lug-tom123 tom12 K y/2 4 63,767,910,4,4 63,990,910,4,4
50/100 lug-tom124 tom12 K y/2 4 139,767,778.364,4,4 139,990,778.364,4,4
50/100 lug-tom125 tom12 K y/2 4 291,767,778.364,4,4 291,990,778.364,4,4
all case-tom10 case-tom10 W y/2 0 215,1015,910,156,156 215,1027,910,165,165 215,1253,910,165,165 215,1265,910,158,158
all seam-tom10 case-tom10 K y/2 0 215,1218,910,167,167 215,1229,910,167,167
all shell-tom10 tom10 W y/2 10 215,1025,910,127,127 215,1251,910,127,127
all ring-tom101025 tom10 K y/2 4 215,1025,910,130,130 215,1031,910,130,130
all ring-tom101251 tom10 K y/2 4 215,1251,910,130,130 215,1257,910,130,130
all head-tom10 tom10 W y/2 12 215,1255,910,124,124 215,1259,910,124,124
50/100 lug-tom100 tom10 K y/2 4 342,1037,910,4,4 342,1242,910,4,4
50/100 lug-tom101 tom10 K y/2 4 278.5,1037,1019.985,4,4 278.5,1242,1019.985,4,4
50/100 lug-tom102 tom10 K y/2 4 151.5,1037,1019.985,4,4 151.5,1242,1019.985,4,4
50/100 lug-tom103 tom10 K y/2 4 88,1037,910,4,4 88,1242,910,4,4
50/100 lug-tom104 tom10 K y/2 4 151.5,1037,800.015,4,4 151.5,1242,800.015,4,4
50/100 lug-tom105 tom10 K y/2 4 278.5,1037,800.015,4,4 278.5,1242,800.015,4,4
all case-snare case-snare W y/2 0 -385,635,910,190,190 -385,647,910,199,199 -385,800,910,199,199 -385,812,910,192,192
all seam-snare case-snare K y/2 0 -385,765,910,201,201 -385,776,910,201,201
all shell-snare snare W y/2 4 -385,645,910,177,177 -385,798,910,177,177
all ring-snare645 snare K y/2 4 -385,645,910,180,180 -385,651,910,180,180
all ring-snare798 snare K y/2 4 -385,798,910,180,180 -385,804,910,180,180
all head-snare snare W y/2 12 -385,802,910,174,174 -385,806,910,174,174
50/100 lug-snare0 snare K y/2 4 -208,657,910,4,4 -208,789,910,4,4
50/100 lug-snare1 snare K y/2 4 -296.5,657,1063.286,4,4 -296.5,789,1063.286,4,4
50/100 lug-snare2 snare K y/2 4 -473.5,657,1063.286,4,4 -473.5,789,1063.286,4,4
50/100 lug-snare3 snare K y/2 4 -562,657,910,4,4 -562,789,910,4,4
50/100 lug-snare4 snare K y/2 4 -473.5,657,756.714,4,4 -473.5,789,756.714,4,4
50/100 lug-snare5 snare K y/2 4 -296.5,657,756.714,4,4 -296.5,789,756.714,4,4
all throne-stem throne W y/2 4 0,49,-340,11,11 0,368,-340,11,11
all throne-foot0 throne K z/2 6 0,144,-340,9,9 0,4,-166,9,9
all throne-foot1 throne K x/2 6 0,144,-340,9,9 148,4,-424,9,9
all throne-foot2 throne K x/2 6 -148,4,-424,9,9 0,144,-340,9,9
all hihat-stand-stem hihat-stand W y/2 4 380,49,120,11,11 380,590,120,11,11
all hihat-stand-foot0 hihat-stand K z/2 6 380,144,120,9,9 380,4,294,9,9
all hihat-stand-foot1 hihat-stand K x/2 6 380,144,120,9,9 528,4,36,9,9
all hihat-stand-foot2 hihat-stand K x/2 6 232,4,36,9,9 380,144,120,9,9
all snare-stand-stem snare-stand W y/2 4 300,49,-220,11,11 300,330,-220,11,11
all snare-stand-foot0 snare-stand K z/2 6 300,144,-220,9,9 300,4,-46,9,9
all snare-stand-foot1 snare-stand K x/2 6 300,144,-220,9,9 448,4,-304,9,9
all snare-stand-foot2 snare-stand K x/2 6 152,4,-304,9,9 300,144,-220,9,9
all crash-stand-stem crash-stand W y/2 4 950,49,280,11,11 950,560,280,11,11
all crash-stand-foot0 crash-stand K z/2 6 950,144,280,9,9 950,4,454,9,9
all crash-stand-foot1 crash-stand K x/2 6 950,144,280,9,9 1098,4,196,9,9
all crash-stand-foot2 crash-stand K x/2 6 802,4,196,9,9 950,144,280,9,9
all ride-stand-stem ride-stand W y/2 4 950,49,-1000,11,11 950,560,-1000,11,11
all ride-stand-foot0 ride-stand K z/2 6 950,144,-1000,9,9 950,4,-826,9,9
all ride-stand-foot1 ride-stand K x/2 6 950,144,-1000,9,9 1098,4,-1084,9,9
all ride-stand-foot2 ride-stand K x/2 6 802,4,-1084,9,9 950,144,-1000,9,9
all seat throne-seat K y/2 8 0,360,-340,162,162 0,416,-340,164,164 0,433,-340,147,147
all crash-upper crash-upper W y/2 4 950,540,280,9,9 950,715,280,9,9
all crash-boom crash-boom K y/2 4 950,695,280,6,6 950,1105,280,6,6
all crash-disc crash-cymbal W y/2 9 950,1087,280,250,250 950,1094,280,250,250 950,1107,280,73,73 950,1130,280,24,24
all ride-upper ride-upper W y/2 4 950,540,-1000,9,9 950,715,-1000,9,9
all ride-boom ride-boom K y/2 4 950,695,-1000,6,6 950,1105,-1000,6,6
all ride-disc ride-cymbal W y/2 9 950,1087,-1000,260,260 950,1094,-1000,260,260 950,1107,-1000,73,73 950,1130,-1000,24,24
all hat-upper hihat-upper W y/2 4 380,576,120,8,8 380,890,120,8,8
all hat859 hihat-rod W y/2 9 380,859,120,178,178 380,866,120,177,177 380,876,120,29,29
all hat882 hihat-rod W y/2 9 380,882,120,178,178 380,889,120,177,177 380,899,120,29,29
all hat-pedal hihat-footboard K y/12 6 250,16,120,105,34 250,33,120,105,34
all pedal kick-footboard K y/12 5 427,17,-340,131,41 427,38,-340,131,41
all beater kick-beater W y/2 4 555,155,-340,6,6 565,378,-340,6,6
all felt kick-beater K y/2 7 565,361,-340,22,26 565,395,-340,25,24
all basket-1 snare-basket W x/2 4 200,400,-288,8,8 300,316,-220,8,8
all basket1 snare-basket W x/2 4 300,316,-220,8,8 400,400,-152,8,8
"""
def draw(a,s):
    plates(Kit("used-drum-kit",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-drum-kit",None,m),s,M,PLATES)
