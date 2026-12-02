"""🖋️ A double-cutaway guitar and its valve combo stand on separate feet linked by a loose lead."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['alder-poly', 'maple-neck', 'rosewood', 'pickguard-abs', 'bone', 'nickel-steel', 'chrome-steel', 'tolex', 'birch-ply', 'grille-cloth', 'steel-chassis', 'valve-glass', 'speaker', 'knob-plastic', 'leather', 'rubber', 'stand-steel', 'foam', 'pvc-cable']
NOTES=text(*["A double-cutaway guitar and its valve combo stand on separate feet linked by a loose lead.","Eine Double-Cut-Gitarre und ihr Röhrencombo stehen getrennt und sind über ein loses Kabel verbunden."])
DECISIONS=bilingual_decisions([["Pickups, six strings, speaker and valve controls.","Tonabnehmer, sechs Saiten, Lautsprecher und Röhrenbedienung."],["Cutaways and speaker rim.","Cutaways und Lautsprecherrand."],["Two horns and separate tripod.","Zwei Hörner und eigenes Stativ."],["Guitar and low combo linked by the lead.","Gitarre und niedriger Combo mit Kabel."]],["A double-cutaway guitar and its valve combo stand on separate feet linked by a loose lead.","Eine Double-Cut-Gitarre und ihr Röhrencombo stehen getrennt und sind über ein loses Kabel verbunden."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all floor amp W y/6 7 310,14,0,310,130 310,39,0,310,130
all cap amp W y/6 7 310,477,0,310,130 310,502,0,310,130
all left-shell amp W y/8 7 12,37,0,12,130 12,479,0,12,130
all right-shell amp W y/8 7 608,37,0,12,130 608,479,0,12,130
all baffle amp L y/8 8 310,39,-122,288,9 310,476,-122,288,9
all basket amp D z/2 12 310,224,-117,143,143 310,224,-67,119,119 310,224,-11,48,48
all magnet amp K z/2 12 310,224,-14,54,54 310,224,39,54,54
all valve-tray amp K y/9 10 310,413,37,284,83 310,477,37,284,83
50/100/200 valve-one amp W y/2 11 124,346,45,11,11 124,404,45,16,16 124,418,45,14,14
50/100/200 valve-two amp W y/2 11 170,346,45,11,11 170,404,45,16,16 170,418,45,14,14
all rear-brace amp W y/10 8 310,75,120,286,9 310,153,120,286,9
all cloth amp D y/12 9 310,47,-135,288,6 310,400,-135,288,6
all speaker amp K z/2 12 310,224,-143,149,149 310,224,-139,149,149
all blackface amp K y/12 10 310,408,-134.5,294,7.5 310,474,-134.5,294,7.5
50/100 knob82 amp W z/2 13 82,438,-147,10,10 82,438,-139,10,10
50/100 knob146 amp W z/2 13 146,438,-147,10,10 146,438,-139,10,10
50/100 knob209 amp W z/2 13 209,438,-147,10,10 209,438,-139,10,10
50/100 knob279 amp W z/2 13 279,438,-147,10,10 279,438,-139,10,10
50/100 knob347 amp W z/2 13 347,438,-147,10,10 347,438,-139,10,10
50/100 knob412 amp W z/2 13 412,438,-147,10,10 412,438,-139,10,10
50/100 knob477 amp W z/2 13 477,438,-147,10,10 477,438,-139,10,10
50/100 knob541 amp W z/2 13 541,438,-147,10,10 541,438,-139,10,10
all foot53-3 amp K y/12 15 53,0,-97,16,13 53,16,-97,16,13
all foot53-197 amp K y/12 15 53,0,97,16,13 53,16,97,16,13
all foot566-3 amp K y/12 15 566,0,-97,16,13 566,16,-97,16,13
all foot566-197 amp K y/12 15 566,0,97,16,13 566,16,97,16,13
all handle amp K x/2 14 239,509,0,9,9 386,509,0,9,9
all body guitar W y/2 0 905,151,1,86,20 902,198,5,148,23 893,302,17,161,22 888,387,25,99,23 892,460,35,117,21 895,483,37,74,19
all left-horn guitar W y/2 0 801,445,31,34,18 763,546,42,15,12
all right-horn guitar W y/2 0 992,442,30,31,18 1021,512,37,14,13
all neck guitar W y/4 1 900,463,35,31,14 900,977,91,21,10
all peghead guitar W y/3 1 901,970,90,22,11 921,1050,98,36,13 936,1136,108,25,10
50/100/200 string0 guitar K y/2 5 884,278,-6,1.2,1.2 889,1002,76,1.2,1.2
50 string1 guitar K y/2 5 890,278,-6,1.2,1.2 893,1002,76,1.2,1.2
50/100/200 string2 guitar K y/2 5 896,278,-6,1.2,1.2 897,1002,76,1.2,1.2
50 string3 guitar K y/2 5 902,278,-6,1.2,1.2 901,1002,76,1.2,1.2
50/100/200 string4 guitar K y/2 5 908,278,-6,1.2,1.2 905,1002,76,1.2,1.2
50 string5 guitar K y/2 5 914,278,-6,1.2,1.2 909,1002,76,1.2,1.2
all pickup324 guitar K y/12 3 900,324,-6.23,42,3.5 900,341,-6.23,42,3.5
all pickup382 guitar K y/12 3 900,382,-0.14,42,3.5 900,399,-0.14,42,3.5
all pickup440 guitar K y/12 3 900,440,5.95,42,3.5 900,457,5.95,42,3.5
all tripod0 stand K y/2 16 1146,5,95,9,9 900,370,95,9,9
all tripod1 stand K y/2 16 777,5,335.755,9,9 900,370,95,9,9
all tripod2 stand K y/2 16 777,5,-145.755,9,9 900,370,95,9,9
all stand-back stand K y/2 16 900,9,95,13,13 899,640,87,13,13
all lead1 cable-1 K y/2 18 470,215,-161,3.5,3.5 565,436,-171,3.5,3.5
all lead2 cable-2 K y/2 18 588,6,-131,3.5,3.5 470,215,-161,3.5,3.5
all lead3 cable-3 K x/2 18 588,6,-131,3.5,3.5 908,4,-91,3.5,3.5
all lead4 cable-4 K y/2 18 908,4,-91,3.5,3.5 971,274,-9,3.5,3.5
all mains mains-cord-2 K z/2 18 75,5,165,3,3 164,5,381,3,3
"""
def draw(a,s):
    plates(Kit("used-electric-guitar-and-combo",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-electric-guitar-and-combo",None,m),s,M,PLATES)
