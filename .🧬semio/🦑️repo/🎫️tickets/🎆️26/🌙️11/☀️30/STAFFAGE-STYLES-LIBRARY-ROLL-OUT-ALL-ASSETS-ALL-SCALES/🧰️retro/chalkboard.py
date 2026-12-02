"""📐 Full-width school board with sliding leaf, chalk trough and a wooden ruler."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-41-study"

def board(s,sketch,sticks,marks):
    f=Fig("chalkboard","🪑️objects/chalkboard",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    for k,(lo,hi) in enumerate([(-1.977,-.003),(.003,1.977)]):
        f.slab("fixed-enamel-"+str(k),"frame",[(lo,.083),(hi,.083),(hi,1.199),(lo,1.199)],.014,.030,"teal-flat","enamel-board",2.01)
    for k,(lo,hi) in enumerate([(-2,-1.965),(-.012,.012),(1.965,2.0)]):
        f.slab("frame-stile-"+str(k),"frame",[(lo,.060),(hi,.060),(hi,1.222),(lo,1.222)],.012,.032,"mustard-flat","aluminium-frame",2.09)
    for k,y in enumerate([.060,1.187]):
        f.slab("fixed-rail-"+str(k),"frame",[(-2,y),(2,y),(2,y+.035),(-2,y+.035)],.012,.032,"mustard-flat","aluminium-frame",2.10)
    f.slab("wall-cleat","frame",[(-1.820,.882),(1.820,.882),(1.820,.923),(-1.820,.923)],.030,.040,"brown-black","aluminium-frame",1.94)
    f.slab("sliding-header","frame",[(-1.992,1.222),(1.992,1.222),(1.992,1.252),(1.985,1.260),(-1.985,1.260),(-1.992,1.252)],-.017,.032,"burnt-orange-flat","aluminium-frame",2.23)
    f.slab("moving-leaf","leaf",[(-1.977,.091),(-.023,.091),(-.023,1.191),(-1.977,1.191)],-.010,.006,"teal-flat","enamel-board",2.14)
    for k,x in enumerate([-1.9825,-.0175]):
        f.slab("leaf-edge-"+str(k),"leaf",[(x-.0175,.068),(x+.0175,.068),(x+.0175,1.214),(x-.0175,1.214)],-.012,.008,"burnt-orange-flat","aluminium-frame",2.17)
        f.path("leaf-pull-"+str(k),"leaf",[(x,.350,-.036,.004),(x,.482,-.036,.004)],"cream","aluminium-frame",2.24,slender=True)
    for k,y in enumerate([.068,1.179]):
        f.slab("leaf-rail-"+str(k),"leaf",[(-1.982,y),(-.018,y),(-.018,y+.035),(-1.982,y+.035)],-.012,.008,"burnt-orange-flat","aluminium-frame",2.18)
    for k,(b,x1,y1,x2,y2) in enumerate(sketch):
        z=-.011 if b=="leaf" else .013
        f.path("chalk-stroke-"+str(k),b,[(x1,y1,z,.004),(x2,y2,z,.004)],"cream","chalk",2.20,slender=True)
    f.slab("chalk-trough","tray",[(-1.992,0),(1.992,0),(1.992,.004),(-1.992,.004)],-.040,.032,"mustard-flat","aluminium-frame",2.18)
    f.slab("trough-back","tray",[(-1.992,.003),(1.992,.003),(1.992,.060),(-1.992,.060)],.025,.032,"mustard-flat","aluminium-frame",2.18)
    for k,(x,l) in enumerate(sticks):
        f.path("chalk-stick-"+str(k),"tray",[(x,.008,-.030,.005),(x+l,.008,-.030,.005)],"cream","chalk",2.22,slender=True)
    f.slab("eraser","tray",[(.900,.003),(1.040,.003),(1.040,.035),(1.034,.038),(.906,.038),(.900,.035)],-.037,.008,"burnt-orange-flat","sponge",2.22)
    f.slab("metre-rule","tray",[(-.700,.003),(.300,.003),(.300,.009),(-.700,.009)],-.035,.005,"mustard-flat","beech-wood",2.23)
    for k,x in enumerate(marks):
        f.path("rule-tick-"+str(k),"tray",[(x,.009,-.032,.0015),(x,.009,-.017,.0015)],"brown-black","beech-wood",2.27,slender=True)
    ch=decisions(("Classroom chalkboard with two fixed panels, one sliding leaf and a full-width chalk trough.","Schultafel mit zwei festen Feldern, einem Schiebeflügel und durchgehender Kreiderinne."),("Chalk diagrams follow their own panels as the leaf moves over the fixed board.","Die Kreidezeichnungen folgen ihren Feldern, wenn sich der Flügel vor der festen Tafel bewegt."),(f"{len(sticks)} chalk sticks share the trough with a ruler and eraser.",f"{len(sticks)} Kreidestücke liegen mit Lineal und Schwamm in der Rinne."),("Minor chalk smudges are omitted.","Kleine Kreidewischspuren entfallen."))
    f.write(ch,ch,{"en":"Sliding school chalkboard with ruler and eraser.","de":"Schultafel mit Schiebeflügel, Lineal und Schwamm."} if s==50 else None)

if __name__=="__main__":
    board(50,[("leaf",-1.56,.42,-.95,.42),("leaf",-.95,.42,-1.10,.88),("leaf",-1.10,.88,-1.56,.42),("leaf",-1.16,.54,-1.06,.54),("frame",.37,.37,.37,.91),("frame",.37,.37,1.49,.37),("frame",.46,.46,.77,.52),("frame",.77,.52,1.05,.72),("frame",1.05,.72,1.40,.83)],[(-1.30,.080),(-1.19,.080),(-1.06,.052)],[-.62,-.52,-.42,-.32,-.22,-.12,-.02,.08,.18])
    board(100,[("leaf",-1.54,.42,-.96,.42),("leaf",-.96,.42,-1.10,.87),("leaf",-1.10,.87,-1.54,.42),("frame",.37,.37,.37,.90),("frame",.37,.37,1.48,.37),("frame",.47,.45,1.40,.82)],[(-1.30,.080),(-1.19,.080)],[-.52,-.32,-.12,.08])
    board(200,[("leaf",-1.52,.42,-.97,.42),("leaf",-.97,.42,-1.10,.85),("leaf",-1.10,.85,-1.52,.42),("frame",.47,.45,1.38,.81)],[(-1.30,.090)],[])
    board(500,[("leaf",-1.50,.43,-.98,.43),("leaf",-.98,.43,-1.10,.84),("leaf",-1.10,.84,-1.50,.43)],[],[])
