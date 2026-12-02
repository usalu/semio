"""🖋️ Square nested cones step down from the ceiling flange to a floating centre."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['powder-coated-steel', 'galvanised-steel']
NOTES=text(*["Square nested cones step down from the ceiling flange to a floating centre.","Quadratische Stufen führen vom Deckenflansch zur schwebenden Mitte."])
DECISIONS=bilingual_decisions([["Four independent baffle lips and collar seams.","Vier Lamellenkanten und Kragenfugen."],["Stepped bladed edges.","Gestufte Lamellenkanten."],["Three shadow slots.","Drei Schattenfugen."],["Flange and central cone stack.","Flansch und mittlerer Konusstapel."]],["Square nested cones step down from the ceiling flange to a floating centre.","Quadratische Stufen führen vom Deckenflansch zur schwebenden Mitte."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all neck body L y/2 1 0,0,0,109,109 0,50,0,109,109
all flange body W y/12 0 0,-8,0,297.5,297.5 0,0,0,297.5,297.5
all outer body W y/14 0 0,-18,0,267,267 0,-14,0,267,267 0,-3,0,236,236
all middle body W y/14 0 0,-36,0,202,202 0,-32,0,202,202 0,-21,0,171,171
all inner body W y/14 0 0,-53,0,130,130 0,-49,0,130,130 0,-38,0,99,99
all cap body W y/14 0 0,-70,0,66,66 0,-66,0,66,66 0,-55,0,35,35
50/100 tie0 body K z/2 1 0,-4,-252,2,2 0,-65,-48,2,2
50/100 tie2 body K z/2 1 0,-65,48,2,2 0,-4,252,2,2
"""
def draw(a,s):
    plates(Kit("ceiling-diffuser",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("ceiling-diffuser",None,m),s,M,PLATES)
