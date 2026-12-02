"""🖋️ Two staggered manuals, a pedalboard and a padded bench complete the veneered organ on its dolly."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['veneer-aged', 'veneer-worn', 'hardboard-aged', 'panel-faded', 'key-acrylic-yellowed', 'key-black-aged', 'key-frame-steel', 'grille-cloth', 'paper-sticker', 'pedal-beech', 'pedal-natural', 'pedal-sharp', 'pedal-felt', 'castor-rubber', 'castor-steel', 'dolly-beech', 'dolly-carpet', 'bench-beech', 'bench-veneer', 'bench-vinyl', 'amp-aluminium']
NOTES=text(*["Two staggered manuals, a pedalboard and a padded bench complete the veneered organ on its dolly.","Zwei versetzte Manuale, Pedalwerk und Polsterbank ergänzen die furnierte Orgel auf dem Rollbrett."])
DECISIONS=bilingual_decisions([["Individual keys, stops and swell pedal.","Einzeltasten, Register und Schweller."],["Two manuals above the pedals.","Zwei Manuale über den Pedalen."],["Bench remains free from the cabinet.","Die Bank steht frei vor dem Gehäuse."],["Console, bench and furniture dolly.","Spieltisch, Bank und Rollbrett."]],["Two staggered manuals, a pedalboard and a padded bench complete the veneered organ on its dolly.","Zwei versetzte Manuale, Pedalwerk und Polsterbank ergänzen die furnierte Orgel auf dem Rollbrett."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all dolly dolly L y/12 15 -38,87,0,307,487 -38,125,0,307,487
all caster6-2 carriage K z/2 13 -264,44,-428,44,44 -264,44,-398,44,44
all caster6-828 carriage K z/2 13 -264,44,398,44,44 -264,44,428,44,44
all caster463-2 carriage K z/2 13 193,44,-428,44,44 193,44,-398,44,44
all caster463-828 carriage K z/2 13 193,44,398,44,44 193,44,428,44,44
all cheek2 cabinet W y/12 0 -28,125,-533,266,17 -28,904,-533,266,17
all console-end2 cabinet W x/8 0 -289,953,-533,146,17 -52,956,-533,145,17 224,866,-533,54,17
all cheek1068 cabinet W y/12 0 -28,125,533,266,17 -28,904,533,266,17
all console-end1068 cabinet W x/8 0 -289,953,533,146,17 -52,956,533,145,17 224,866,533,54,17
all speaker cabinet D y/12 7 -195,219,0,18,505 -195,747,0,18,505
all back cabinet W y/12 2 -279.5,145,0,15.5,513 -279.5,1096,0,15.5,513
all top cabinet W y/12 0 -155,1079,0,141,549 -155,1108,0,141,549
all manual-low cabinet W y/12 4 141.5,799,-0.5,62.5,482.5 141.5,811,-0.5,62.5,482.5
50/100 join-low0 cabinet K y/12 5 144,811,-481.2,55,0.8 144,812,-481.2,55,0.8
50/100/200 black-low0 cabinet K y/12 5 111,811,-463.5,31,7.5 111,823,-463.5,31,7.5
50/100 join-low1 cabinet K y/12 5 144,811,-449.2,55,0.8 144,812,-449.2,55,0.8
50/100/200 black-low1 cabinet K y/12 5 111,811,-431.5,31,7.5 111,823,-431.5,31,7.5
50/100 join-low2 cabinet K y/12 5 144,811,-417.2,55,0.8 144,812,-417.2,55,0.8
50/100 join-low3 cabinet K y/12 5 144,811,-385.2,55,0.8 144,812,-385.2,55,0.8
50/100/200 black-low3 cabinet K y/12 5 111,811,-367.5,31,7.5 111,823,-367.5,31,7.5
50/100 join-low4 cabinet K y/12 5 144,811,-353.2,55,0.8 144,812,-353.2,55,0.8
50/100/200 black-low4 cabinet K y/12 5 111,811,-335.5,31,7.5 111,823,-335.5,31,7.5
50/100 join-low5 cabinet K y/12 5 144,811,-321.2,55,0.8 144,812,-321.2,55,0.8
50/100/200 black-low5 cabinet K y/12 5 111,811,-303.5,31,7.5 111,823,-303.5,31,7.5
50/100 join-low6 cabinet K y/12 5 144,811,-289.2,55,0.8 144,812,-289.2,55,0.8
50/100 join-low7 cabinet K y/12 5 144,811,-257.2,55,0.8 144,812,-257.2,55,0.8
50/100/200 black-low7 cabinet K y/12 5 111,811,-239.5,31,7.5 111,823,-239.5,31,7.5
50/100 join-low8 cabinet K y/12 5 144,811,-225.2,55,0.8 144,812,-225.2,55,0.8
50/100/200 black-low8 cabinet K y/12 5 111,811,-207.5,31,7.5 111,823,-207.5,31,7.5
50/100 join-low9 cabinet K y/12 5 144,811,-193.2,55,0.8 144,812,-193.2,55,0.8
50/100 join-low10 cabinet K y/12 5 144,811,-161.2,55,0.8 144,812,-161.2,55,0.8
50/100/200 black-low10 cabinet K y/12 5 111,811,-143.5,31,7.5 111,823,-143.5,31,7.5
50/100 join-low11 cabinet K y/12 5 144,811,-129.2,55,0.8 144,812,-129.2,55,0.8
50/100/200 black-low11 cabinet K y/12 5 111,811,-111.5,31,7.5 111,823,-111.5,31,7.5
50/100 join-low12 cabinet K y/12 5 144,811,-97.2,55,0.8 144,812,-97.2,55,0.8
50/100/200 black-low12 cabinet K y/12 5 111,811,-79.5,31,7.5 111,823,-79.5,31,7.5
50/100 join-low13 cabinet K y/12 5 144,811,-65.2,55,0.8 144,812,-65.2,55,0.8
50/100 join-low14 cabinet K y/12 5 144,811,-33.2,55,0.8 144,812,-33.2,55,0.8
50/100/200 black-low14 cabinet K y/12 5 111,811,-15.5,31,7.5 111,823,-15.5,31,7.5
50/100 join-low15 cabinet K y/12 5 144,811,-1.2,55,0.8 144,812,-1.2,55,0.8
50/100/200 black-low15 cabinet K y/12 5 111,811,16.5,31,7.5 111,823,16.5,31,7.5
50/100 join-low16 cabinet K y/12 5 144,811,30.8,55,0.8 144,812,30.8,55,0.8
50/100 join-low17 cabinet K y/12 5 144,811,62.8,55,0.8 144,812,62.8,55,0.8
50/100/200 black-low17 cabinet K y/12 5 111,811,80.5,31,7.5 111,823,80.5,31,7.5
50/100 join-low18 cabinet K y/12 5 144,811,94.8,55,0.8 144,812,94.8,55,0.8
50/100/200 black-low18 cabinet K y/12 5 111,811,112.5,31,7.5 111,823,112.5,31,7.5
50/100 join-low19 cabinet K y/12 5 144,811,126.8,55,0.8 144,812,126.8,55,0.8
50/100/200 black-low19 cabinet K y/12 5 111,811,144.5,31,7.5 111,823,144.5,31,7.5
50/100 join-low20 cabinet K y/12 5 144,811,158.8,55,0.8 144,812,158.8,55,0.8
50/100 join-low21 cabinet K y/12 5 144,811,190.8,55,0.8 144,812,190.8,55,0.8
50/100/200 black-low21 cabinet K y/12 5 111,811,208.5,31,7.5 111,823,208.5,31,7.5
50/100 join-low22 cabinet K y/12 5 144,811,222.8,55,0.8 144,812,222.8,55,0.8
50/100/200 black-low22 cabinet K y/12 5 111,811,240.5,31,7.5 111,823,240.5,31,7.5
50/100 join-low23 cabinet K y/12 5 144,811,254.8,55,0.8 144,812,254.8,55,0.8
50/100 join-low24 cabinet K y/12 5 144,811,286.8,55,0.8 144,812,286.8,55,0.8
50/100/200 black-low24 cabinet K y/12 5 111,811,304.5,31,7.5 111,823,304.5,31,7.5
50/100 join-low25 cabinet K y/12 5 144,811,318.8,55,0.8 144,812,318.8,55,0.8
50/100/200 black-low25 cabinet K y/12 5 111,811,336.5,31,7.5 111,823,336.5,31,7.5
all manual-high cabinet W y/12 4 31.5,873,-0.5,62.5,482.5 31.5,885,-0.5,62.5,482.5
50/100 join-high0 cabinet K y/12 5 34,885,-382.2,55,0.8 34,886,-382.2,55,0.8
50/100/200 black-high0 cabinet K y/12 5 1,885,-364.5,31,7.5 1,897,-364.5,31,7.5
50/100 join-high1 cabinet K y/12 5 34,885,-350.2,55,0.8 34,886,-350.2,55,0.8
50/100/200 black-high1 cabinet K y/12 5 1,885,-332.5,31,7.5 1,897,-332.5,31,7.5
50/100 join-high2 cabinet K y/12 5 34,885,-318.2,55,0.8 34,886,-318.2,55,0.8
50/100 join-high3 cabinet K y/12 5 34,885,-286.2,55,0.8 34,886,-286.2,55,0.8
50/100/200 black-high3 cabinet K y/12 5 1,885,-268.5,31,7.5 1,897,-268.5,31,7.5
50/100 join-high4 cabinet K y/12 5 34,885,-254.2,55,0.8 34,886,-254.2,55,0.8
50/100/200 black-high4 cabinet K y/12 5 1,885,-236.5,31,7.5 1,897,-236.5,31,7.5
50/100 join-high5 cabinet K y/12 5 34,885,-222.2,55,0.8 34,886,-222.2,55,0.8
50/100/200 black-high5 cabinet K y/12 5 1,885,-204.5,31,7.5 1,897,-204.5,31,7.5
50/100 join-high6 cabinet K y/12 5 34,885,-190.2,55,0.8 34,886,-190.2,55,0.8
50/100 join-high7 cabinet K y/12 5 34,885,-158.2,55,0.8 34,886,-158.2,55,0.8
50/100/200 black-high7 cabinet K y/12 5 1,885,-140.5,31,7.5 1,897,-140.5,31,7.5
50/100 join-high8 cabinet K y/12 5 34,885,-126.2,55,0.8 34,886,-126.2,55,0.8
50/100/200 black-high8 cabinet K y/12 5 1,885,-108.5,31,7.5 1,897,-108.5,31,7.5
50/100 join-high9 cabinet K y/12 5 34,885,-94.2,55,0.8 34,886,-94.2,55,0.8
50/100 join-high10 cabinet K y/12 5 34,885,-62.2,55,0.8 34,886,-62.2,55,0.8
50/100/200 black-high10 cabinet K y/12 5 1,885,-44.5,31,7.5 1,897,-44.5,31,7.5
50/100 join-high11 cabinet K y/12 5 34,885,-30.2,55,0.8 34,886,-30.2,55,0.8
50/100/200 black-high11 cabinet K y/12 5 1,885,-12.5,31,7.5 1,897,-12.5,31,7.5
50/100 join-high12 cabinet K y/12 5 34,885,1.8,55,0.8 34,886,1.8,55,0.8
50/100/200 black-high12 cabinet K y/12 5 1,885,19.5,31,7.5 1,897,19.5,31,7.5
50/100 join-high13 cabinet K y/12 5 34,885,33.8,55,0.8 34,886,33.8,55,0.8
50/100 join-high14 cabinet K y/12 5 34,885,65.8,55,0.8 34,886,65.8,55,0.8
50/100/200 black-high14 cabinet K y/12 5 1,885,83.5,31,7.5 1,897,83.5,31,7.5
50/100 join-high15 cabinet K y/12 5 34,885,97.8,55,0.8 34,886,97.8,55,0.8
50/100/200 black-high15 cabinet K y/12 5 1,885,115.5,31,7.5 1,897,115.5,31,7.5
50/100 join-high16 cabinet K y/12 5 34,885,129.8,55,0.8 34,886,129.8,55,0.8
50/100 join-high17 cabinet K y/12 5 34,885,161.8,55,0.8 34,886,161.8,55,0.8
50/100/200 black-high17 cabinet K y/12 5 1,885,179.5,31,7.5 1,897,179.5,31,7.5
50/100 join-high18 cabinet K y/12 5 34,885,193.8,55,0.8 34,886,193.8,55,0.8
50/100/200 black-high18 cabinet K y/12 5 1,885,211.5,31,7.5 1,897,211.5,31,7.5
50/100 join-high19 cabinet K y/12 5 34,885,225.8,55,0.8 34,886,225.8,55,0.8
50/100/200 black-high19 cabinet K y/12 5 1,885,243.5,31,7.5 1,897,243.5,31,7.5
50/100 join-high20 cabinet K y/12 5 34,885,257.8,55,0.8 34,886,257.8,55,0.8
50/100 join-high21 cabinet K y/12 5 34,885,289.8,55,0.8 34,886,289.8,55,0.8
50/100/200 black-high21 cabinet K y/12 5 1,885,307.5,31,7.5 1,897,307.5,31,7.5
50/100 join-high22 cabinet K y/12 5 34,885,321.8,55,0.8 34,886,321.8,55,0.8
50/100/200 black-high22 cabinet K y/12 5 1,885,339.5,31,7.5 1,897,339.5,31,7.5
50/100 join-high23 cabinet K y/12 5 34,885,353.8,55,0.8 34,886,353.8,55,0.8
50/100 join-high24 cabinet K y/12 5 34,885,385.8,55,0.8 34,886,385.8,55,0.8
50/100/200 black-high24 cabinet K y/12 5 1,885,403.5,31,7.5 1,897,403.5,31,7.5
50/100 join-high25 cabinet K y/12 5 34,885,417.8,55,0.8 34,886,417.8,55,0.8
50/100/200 black-high25 cabinet K y/12 5 1,885,435.5,31,7.5 1,897,435.5,31,7.5
all panel cabinet L y/12 3 -93,959,0.5,55,482.5 -93,998,0.5,55,482.5
50/100 stop0 cabinet K y/12 3 -76,997,-400.5,17,17.5 -76,1006,-400.5,17,17.5
50/100 stop1 cabinet W y/12 3 -76,997,-337.5,17,17.5 -76,1006,-337.5,17,17.5
50/100 stop2 cabinet W y/12 3 -76,997,-274.5,17,17.5 -76,1006,-274.5,17,17.5
50/100 stop3 cabinet K y/12 3 -76,997,-211.5,17,17.5 -76,1006,-211.5,17,17.5
50/100 stop4 cabinet W y/12 3 -76,997,-148.5,17,17.5 -76,1006,-148.5,17,17.5
50/100 stop5 cabinet W y/12 3 -76,997,-85.5,17,17.5 -76,1006,-85.5,17,17.5
50/100 stop6 cabinet K y/12 3 -76,997,-22.5,17,17.5 -76,1006,-22.5,17,17.5
50/100 stop7 cabinet W y/12 3 -76,997,40.5,17,17.5 -76,1006,40.5,17,17.5
50/100 stop8 cabinet W y/12 3 -76,997,103.5,17,17.5 -76,1006,103.5,17,17.5
50/100 stop9 cabinet K y/12 3 -76,997,166.5,17,17.5 -76,1006,166.5,17,17.5
50/100 stop10 cabinet W y/12 3 -76,997,229.5,17,17.5 -76,1006,229.5,17,17.5
50/100 stop11 cabinet W y/12 3 -76,997,292.5,17,17.5 -76,1006,292.5,17,17.5
all cover key-cover W x/9 0 -37,1109,0,8,512 182,935,0,7,512
all pedal-base pedalboard K y/12 12 75,127,-219.5,124,253.5 75,158,-219.5,124,253.5
all pedal0 pedalboard W y/12 9 125.5,155,-451,91.5,13 125.5,175,-451,91.5,13
all pedal1 pedalboard W y/12 9 125.5,155,-413,91.5,13 125.5,175,-413,91.5,13
all pedal2 pedalboard W y/12 9 125.5,155,-375,91.5,13 125.5,175,-375,91.5,13
all pedal3 pedalboard W y/12 9 125.5,155,-337,91.5,13 125.5,175,-337,91.5,13
all pedal4 pedalboard W y/12 9 125.5,155,-299,91.5,13 125.5,175,-299,91.5,13
all pedal5 pedalboard W y/12 9 125.5,155,-261,91.5,13 125.5,175,-261,91.5,13
all pedal6 pedalboard W y/12 9 125.5,155,-223,91.5,13 125.5,175,-223,91.5,13
all pedal7 pedalboard W y/12 9 125.5,155,-185,91.5,13 125.5,175,-185,91.5,13
all pedal8 pedalboard W y/12 9 125.5,155,-147,91.5,13 125.5,175,-147,91.5,13
all pedal9 pedalboard W y/12 9 125.5,155,-109,91.5,13 125.5,175,-109,91.5,13
all pedal10 pedalboard W y/12 9 125.5,155,-71,91.5,13 125.5,175,-71,91.5,13
all pedal11 pedalboard W y/12 9 125.5,155,-33,91.5,13 125.5,175,-33,91.5,13
all pedal12 pedalboard W y/12 9 125.5,155,5,91.5,13 125.5,175,5,91.5,13
all swell swell-pedal D y/12 12 138.5,171,238,67.5,42 138.5,209,238,67.5,42
all bench-top bench K y/6 19 496,475,0,154,383 496,525,0,154,383
all bench-leg371-3 bench W y/12 17 371,0,-347,15,15 371,478,-347,15,15
all bench-leg371-697 bench W y/12 17 371,0,347,15,15 371,478,347,15,15
all bench-leg621-3 bench W y/12 17 621,0,-347,15,15 621,478,-347,15,15
all bench-leg621-697 bench W y/12 17 621,0,347,15,15 621,478,347,15,15
"""
def draw(a,s):
    plates(Kit("used-electronic-organ",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-electronic-organ",None,m),s,M,PLATES)
