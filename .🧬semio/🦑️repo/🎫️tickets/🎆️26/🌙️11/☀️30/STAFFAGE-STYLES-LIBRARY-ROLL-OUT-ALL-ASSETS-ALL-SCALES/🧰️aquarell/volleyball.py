"""🏐 Indoor volleyball painted in eight spiralling cover panels."""
import math
from ball_patch import patch
from garden import draw

PALETTE={"gold":("cover-yellow","yellow-ochre",.80),"blue":("cover-blue","ultramarine",.80)}

def cover(page, latitudes, breadth, twist):
    r=.105
    for panel in range(8):
        rows=[]
        for j in range(latitudes+1):
            t=j/latitudes
            height=-math.cos(math.pi*t)
            radius=math.sin(math.pi*t)
            row=[]
            for k in range(breadth+1):
                bearing=math.pi*(.5+(panel+k/breadth)/4)+twist*(t-.5)
                row.append((r*radius*math.cos(bearing),r*(1+height),r*radius*math.sin(bearing)))
            rows.append(row)
        patch(page,"panel-"+str(panel+1),"blue" if panel%2 else "gold",rows,(0,r,0))

def scale50(p):
    cover(p,18,5,1.05)

def scale100(p):
    cover(p,14,4,1.02)

def scale200(p):
    cover(p,10,3,.99)

def scale500(p):
    cover(p,8,2,.96)

draw("🪑️objects/volleyball","floor",PALETTE,[("Eight spiralling indoor ball panels","Acht gedrehte Bahnen des Hallenballs"),("Alternating blue and ochre on a round shell","Blau und Ocker auf runder Hülle")],[
    (50,scale50,(0,0,.105,.105,.002),("Curved seam bands","Geschwungene Nahtbahnen"),("Fine cover grain","Feine Oberflächenkörnung")),
    (100,scale100,(0,0,.105,.105,.002),("Eight panel washes","Acht Bahnlasuren"),("Fine stitch marks","Feine Stichmarken")),
    (200,scale200,(0,0,.105,.105,.002),("Broader spiral bands","Breitere Spiralbahnen"),("Cover embossing","Oberflächenprägung")),
    (500,scale500,(0,0,.105,.105,.002),("Round two-colour ball","Runder zweifarbiger Ball"),("Minute seam relief","Feines Nahtrelief"))
])
