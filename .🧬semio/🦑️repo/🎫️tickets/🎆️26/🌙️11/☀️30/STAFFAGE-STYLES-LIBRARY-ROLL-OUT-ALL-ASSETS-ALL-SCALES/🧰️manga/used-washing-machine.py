"""🖋️ The washer’s round glass door covers a perforated drum below the detergent drawer and selector."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pallet-softwood', 'enamelled-steel-aged', 'galvanised-steel', 'steel-foot', 'melamine-chipboard-aged', 'abs-aged', 'abs-chrome-worn', 'door-glass', 'pvc-hose', 'pp-tub', 'stainless-steel']
NOTES=text(*["The washer’s round glass door covers a perforated drum below the detergent drawer and selector.","Die runde Glastür deckt die gelochte Trommel unter Waschmittelschublade und Wähler ab."])
DECISIONS=bilingual_decisions([["Door catch, drum holes, drawer lip and pallet boards.","Türgriff, Trommellöcher, Schubladengriff und Palettenbretter."],["Port glass separates from the dark tub mouth.","Türglas hebt sich von der dunklen Bottichöffnung ab."],["Drawer and dial flank the fascia.","Schublade und Wähler gliedern die Blende."],["Round washer window above pallet blocks.","Rundes Waschmaschinenfenster über Palettenklötzen."]],["The washer’s round glass door covers a perforated drum below the detergent drawer and selector.","Die runde Glastür deckt die gelochte Trommel unter Waschmittelschublade und Wähler ab."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bottom3 pallet L y/12 0 0,0,-242,400,48 0,27,-242,400,48
all block2-3 pallet W y/12 0 -333,27,-242,55,47 -333,118,-242,55,47
all block335-3 pallet W y/12 0 0,27,-242,55,47 0,118,-242,55,47
all block668-3 pallet W y/12 0 333,27,-242,55,47 333,118,-242,55,47
all bottom245 pallet L y/12 0 0,0,0,400,48 0,27,0,400,48
all block2-245 pallet W y/12 0 -333,27,0,55,47 -333,118,0,55,47
all block335-245 pallet W y/12 0 0,27,0,55,47 0,118,0,55,47
all block668-245 pallet W y/12 0 333,27,0,55,47 333,118,0,55,47
all bottom487 pallet L y/12 0 0,0,242,400,48 0,27,242,400,48
all block2-487 pallet W y/12 0 -333,27,242,55,47 -333,118,242,55,47
all block335-487 pallet W y/12 0 0,27,242,55,47 0,118,242,55,47
all block668-487 pallet W y/12 0 333,27,242,55,47 333,118,242,55,47
all slat5 pallet W y/12 0 -340,118,0,60,300 -340,144,0,60,300
all slat177 pallet W y/12 0 -168,118,0,60,300 -168,144,0,60,300
all slat345 pallet W y/12 0 0,118,0,60,300 0,144,0,60,300
all slat515 pallet W y/12 0 170,118,0,60,300 170,144,0,60,300
all slat685 pallet W y/12 0 340,118,0,60,300 340,144,0,60,300
all base cabinet K y/12 2 -19.5,164,0,270.5,294 -19.5,203,0,270.5,294
all enamel cabinet W y/12 1 -18.5,201,0,270.5,296 -18.5,969,0,270.5,296
all worktop cabinet W y/12 4 -12.5,969,0,279.5,298 -12.5,994,0,279.5,298
all tub cabinet K x/2 9 248,624,0,189,189 256,624,0,189,189
all drum drum L x/2 10 244,624,0,146,146 257,624,0,146,146
50/100 port0 drum K x/2 10 256,727,0,7,7 257.5,727,0,7,7
50/100 port1 drum K x/2 10 256,713.201,51.5,7,7 257.5,713.201,51.5,7,7
50/100 port2 drum K x/2 10 256,675.5,89.201,7,7 257.5,675.5,89.201,7,7
50/100 port3 drum K x/2 10 256,624,103,7,7 257.5,624,103,7,7
50/100 port4 drum K x/2 10 256,572.5,89.201,7,7 257.5,572.5,89.201,7,7
50/100 port5 drum K x/2 10 256,534.799,51.5,7,7 257.5,534.799,51.5,7,7
50/100 port6 drum K x/2 10 256,521,0,7,7 257.5,521,0,7,7
50/100 port7 drum K x/2 10 256,534.799,-51.5,7,7 257.5,534.799,-51.5,7,7
50/100 port8 drum K x/2 10 256,572.5,-89.201,7,7 257.5,572.5,-89.201,7,7
50/100 port9 drum K x/2 10 256,624,-103,7,7 257.5,624,-103,7,7
50/100 port10 drum K x/2 10 256,675.5,-89.201,7,7 257.5,675.5,-89.201,7,7
50/100 port11 drum K x/2 10 256,713.201,-51.5,7,7 257.5,713.201,-51.5,7,7
all door door W x/2 6 257,624,0,173,173 284,624,0,169,169
all window door D x/2 7 284,624,0,132,132 294,624,0,120,120
all catch door K y/12 5 287,603,149.5,7,11.5 287,650,149.5,7,11.5
all fascia cabinet L y/12 5 254,852,0,4,294 254,967,0,4,294
all drawer cabinet W y/12 5 260,865,180,3,95 260,954,180,3,95
all slot cabinet K y/12 5 264,871,183,1,69 264,891,183,1,69
all selector cabinet W x/2 5 257,911,-175,34,34 276,911,-175,32,32
all foot1-5 cabinet D y/12 3 -244,144,-245,16,16 -244,167,-245,16,16
all foot1-495 cabinet D y/12 3 -244,144,245,16,16 -244,167,245,16,16
all foot452-5 cabinet D y/12 3 207,144,-245,16,16 207,167,-245,16,16
all foot452-495 cabinet D y/12 3 207,144,245,16,16 207,167,245,16,16
all coil cabinet D y/12 8 -299,384,-5,13,104 -299,555,-5,13,104
"""
def draw(a,s):
    plates(Kit("used-washing-machine",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-washing-machine",None,m),s,M,PLATES)
