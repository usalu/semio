"""🖋️ A tall fluted standard and glazed post-top lantern pivot on a low hinge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete-weathered', 'galv-steel-weathered', 'cast-aluminium-painted', 'aluminium-6060-painted', 'aluminium-bare-oxidised', 'polycarbonate-yellowed', 'polycarbonate-new', 'led-heatsink', 'polyamide-grey', 'spray-paint', 'algae-film', 'sticker-paper']
NOTES=text(*["A tall fluted standard and glazed post-top lantern pivot on a low hinge.","Ein hoher kannelierter Mast mit verglaster Aufsatzleuchte kippt am Fußgelenk."])
DECISIONS=bilingual_decisions([["Pane bars, finial, door and shaft collars.","Scheibenstreben, Spitze, Tür und Mastringe."],["Four glazing bars and neck rings.","Vier Scheibenstreben und Halsringe."],["Lantern cap, glazing and pedestal.","Laternenhaube, Verglasung und Sockel."],["Tapered standard and peaked lantern.","Verjüngter Mast und spitze Laterne."]],["A tall fluted standard and glazed post-top lantern pivot on a low hinge.","Ein hoher kannelierter Mast mit verglaster Aufsatzleuchte kippt am Fußgelenk."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot foundation W y/8 0 0,0,0,198,198 0,80,0,198,198
all hinge hinge K z/2 1 150,95,-85,32,32 150,95,85,32,32
all pedestal column W y/2 2 0,89,0,146,146 0,125,0,155,155 0,172,0,131,131 0,270,0,112,112 0,620,0,111,111 0,664,0,124,124 0,724,0,81,81 0,766,0,68,68
all shaft column W y/2 3 0,710,0,71,71 0,3605,0,43,43 0,3655,0,58,58
all door door L y/12 2 -113.5,314,0,3.5,49 -113.5,572,0,3.5,49
50/100 ring145 column K y/2 4 0,145,0,152,152 0,159,0,152,152
50/100 ring632 column K y/2 4 0,632,0,124,124 0,646,0,124,124
50/100 ring718 column K y/2 4 0,718,0,81,81 0,732,0,81,81
50/100 ring3515 column K y/2 4 0,3515,0,53,53 0,3529,0,53,53
50/100 ring3618 column K y/2 4 0,3618,0,53,53 0,3632,0,53,53
all neck lantern K y/2 2 0,3648,0,55,55 0,3745,0,96,96 0,3804,0,132,132
all glazing lantern W y/6 5 0,3798,0,119,119 0,4259,0,185,185
all mullion-1-minus-1 lantern K y/2 2 -107,3794,-107,11,11 -167,4264,-167,11,11
all mullion-1-plus-1 lantern K y/2 2 -107,3794,107,11,11 -167,4264,167,11,11
all mullion1-minus-1 lantern K y/2 2 107,3794,-107,11,11 167,4264,-167,11,11
all mullion1-plus-1 lantern K y/2 2 107,3794,107,11,11 167,4264,167,11,11
all cap lantern K y/3 2 0,4252,0,214,214 0,4292,0,245,245 0,4331,0,220,220 0,4478,0,64,64 0,4499,0,34,34
all finial lantern W y/2 2 0,4485,0,20,20 0,4526,0,33,33 0,4560,0,29,29 0,4640,0,5,5
50 sticker column W y/12 11 -112.5,393,-4.5,1.5,17.5 -112.5,428,-4.5,1.5,17.5
"""
def draw(a,s):
    plates(Kit("used-park-lantern",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-park-lantern",None,m),s,M,PLATES)
