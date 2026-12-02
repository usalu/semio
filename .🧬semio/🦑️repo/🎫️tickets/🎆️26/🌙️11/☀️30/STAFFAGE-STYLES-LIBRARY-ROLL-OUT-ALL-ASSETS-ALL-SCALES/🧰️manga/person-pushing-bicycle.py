"""🖋️ White quilted coat beside a dark step-through frame, open spoked wheels, chain guard and sprung white saddle."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["White quilted coat beside a dark step-through frame, open spoked wheels, chain guard and sprung white saddle.","Weiße Steppjacke neben tiefem dunklem Rahmen mit offenen Speichenrädern, Kettenschutz und gefedertem weißem Sattel."])
DECISIONS=bilingual_decisions([["White quilted coat beside a dark step-through frame, open spoked wheels, chain guard and sprung white saddle.","Weiße Steppjacke neben tiefem dunklem Rahmen mit offenen Speichenrädern, Kettenschutz und gefedertem weißem Sattel."],["A pale saddle and contrasting handlebar grips sit above inked tyres and two frame rails.","Heller Sattel und abgesetzte Griffe sitzen über Tuschebereifung und zwei Rahmenrohren."],["Six visible spokes, black tyres and a low bent frame accompany the walker.","Sechs sichtbare Speichen, schwarze Reifen und ein tiefer Rahmen begleiten die gehende Person."],["Two open wheels and a step-through frame below the white jacket.","Zwei offene Räder und ein tiefer Rahmen unter der weißen Jacke."]],["The wheel centres are 1.14 m apart. Frame, steering, stand, pedals and walker have separate joints.","Die Radachsen liegen 1,14 m auseinander. Rahmen, Lenkung, Ständer, Pedale und Person haben eigene Gelenke."],["Manufacturer marks, reflectors and cable housings.","Markenzeichen, Reflektoren und Bowdenzughüllen."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","winter-jacket","denim","leather-shoe","rubber","paint","alloy","saddle-skin","chrome","plastic","spoke-wire")
FRAME="""
all pelvis pelvis K y 3 -253,845,205,107,143 -255,954,205,123,155 -255,1041,205,114,141
50 coat torso W y 2 -255,1004,205,130,165 -255,1042,205,134,170 -250,1180,205,118,156 -252,1342,205,137,180 -254,1440,205,124,186 -255,1514,205,078,097
100 coat torso W y 2 -255,1005,205,132,167 -251,1175,205,119,156 -252,1373,205,136,182 -255,1463,205,114,167 -255,1513,205,078,098
200 coat torso W y 2 -255,1004,205,132,167 -250,1191,205,120,157 -252,1405,205,134,184 -256,1514,205,081,099
500 coat torso W y 2 -256,1004,205,133,168 -252,1390,205,137,184 -255,1513,205,082,101
all scarf neck K y 2 -259,1471,205,097,092 -261,1525,205,102,100 -257,1569,205,077,078
all neck neck W y 0 -255,1504,205,055,051 -260,1620,205,046,044
all cheek head W y 0 -232,1548,205,031,032 -241,1590,205,071,061 -258,1669,205,088,077 -270,1730,205,071,068
50 windswept-hair head K y 1 -290,1637,205,069,064 -281,1682,205,085,080 -273,1740,205,086,082 -282,1783,205,063,060 -287,1809,205,027,026
100 windswept-hair head K y 1 -292,1638,205,069,065 -275,1711,205,089,082 -278,1771,205,073,067 -287,1810,205,028,026
200 windswept-hair head K y 1 -291,1640,205,070,065 -275,1730,205,089,083 -286,1810,205,030,028
500 windswept-hair head K y 1 -293,1641,205,071,067 -276,1737,205,090,083 -285,1812,205,031,029
all saddle frame W x 8 -377,930,-135,011,033 -337,937,-135,026,079 -277,942,-135,023,079 -206,941,-135,013,035 -154,939,-135,009,019
all chain-guard frame W x 6 -653,335,-174,026,011 -578,348,-174,040,012 -280,337,-174,050,011 -101,315,-174,099,013 -019,309,-174,068,013
all pedal-near pedal-n K z/9 7 70,300,-264,047,013 70,300,-179,047,013
all pedal-far pedal-f K z/9 7 -270,300,-092,047,013 -270,300,-008,047,013
50/100 headlamp steer W x/2 9 382,752,-135,018,018 426,754,-135,034,034 476,754,-135,033,033
50/100 rack frame K x 6 -955,710,-135,009,045 -493,710,-135,009,045
200/500 rack frame K x 6 -962,709,-135,010,045 -492,709,-135,010,045
"""
TYRES={"50":(345,321,15,32),"100":(345,320,16,24),"200":(345,316,17,20),"500":(345,311,18,16)}
def figure(k,s):
    plates(k,s,M,FRAME)
    fine=s in ("50","100")
    rich=s=="50"
    for suf,sg in (("l",1),("r",-1)):
        def part(id,bone,c,axis,slot,string):
            rows=[]
            for row in string.split():
                x,y,z,r,t=map(int,row.split(","))
                rows.append(f"{x},{y},{205+sg*z},{r},{t}")
            profile(k,id+"-"+suf,bone+"-"+suf,c,axis,M[slot]," ".join(rows))
        part("upper-sleeve","upper-arm","W","y",2,"-251,1100,183,053,051 -253,1244,183,061,058 -254,1382,184,073,070 -254,1452,177,054,049")
        part("cuff","forearm","W","y",2,"-249,831,183,041,038 -247,970,183,049,045 -252,1119,183,054,051")
        part("grip","hand","W","y",0,"-238,666,183,026,023 -243,739,183,039,027 -250,839,183,032,025")
        part("jeans","thigh","D" if s!="500" else "K","y",3,"-249,492,095,064,057 -246,591,095,071,064 -259,808,095,092,076 -255,954,095,089,077")
        part("jean-calf","shank","D" if s!="500" else "K","y",3,"-248,091,095,046,040 -258,284,095,060,052 -249,525,095,065,058")
        part("trainer","foot","K","x",4,"-331,050,095,052,047 -248,060,095,062,052 -123,034,095,036,050")
        part("toe","toe","K","x",4,"-143,034,095,036,047 -096,034,095,036,051 -040,026,095,026,035")
        def line(i,b,mat,c,a,b1,w,r):stroke(k,i+"-"+suf,b,c,M[mat],f"{a[0]},{a[1]},{-135+sg*a[2]},{w} {b1[0]},{b1[1]},{-135+sg*b1[2]},{r}",role="body")
        line("chainstay","frame",6,"K",(-580,345,48),(-100,300,46),11,15)
        line("seatstay","frame",6,"K",(-580,345,48),(-256,839,24),11,13)
        line("fork","steer",6,"K",(388,689,50),(560,345,56),16,10)
        line("swept-bar","steer",9,"K",(316,1035,0),(82,1052,233),13,13)
        line("handlegrip","steer",5,"K",(82,1052,230),(10,1047,306),17,14)
        if fine:
            line("rackstay","frame",7,"K",(-580,349,55),(-857,703,43),6,6)
            line("fork-glint","steer",9,"W",(425,609,60),(529,390,66),4,2)
            if rich:line("handle-flash","steer",9,"W",(295,1043,32),(168,1054,148),4,2)
    for id,bone,slot,ink,ends in (
        ("seat-tube","frame",6,"K","-100,300,-135,24 -276,864,-135,20"),
        ("lower-rail","frame",6,"K","-96,319,-135,23 306,763,-135,25"),
        ("loop-rear","frame",6,"K","-198,610,-135,17 -68,481,-135,17"),
        ("loop-front","frame",6,"K","-68,481,-135,17 322,834,-135,18"),
        ("head-tube","frame",6,"K","305,757,-135,27 334,880,-135,26"),
        ("stem","steer",9,"W","294,918,-135,15 314,1036,-135,14"),
        ("seatpost","frame",9,"W","-274,851,-135,13 -295,931,-135,13"),
        ("crank-near","crank",7,"K","-100,300,-192,12 69,300,-192,11"),
        ("crank-far","crank",7,"K","-100,300,-079,12 -270,300,-079,11"),
        ("kickstand","stand",9,"K","-215,205,-135,8 -511,182,-157,7"),
    ):stroke(k,id,bone,ink,M[slot],ends,role="body")
    for bone,x in (("wheel-f",560),("wheel-r",-580)):
        outer,inner,thick,count=TYRES[s]
        rad=(outer+inner)/2
        y=345
        if k.m:
            k.m.rev("tyre-"+bone,bone,"black",(x/1000,y/1000+k.lift[1],-.135),(0,0,1),[(-thick/1000,inner/1000),(-thick/1000,rad/1000),(0,outer/1000),(thick/1000,rad/1000),(thick/1000,inner/1000),(-thick/1000,inner/1000)],material="rubber")
        else:
            for i in range(count):
                def spot(j):return (x+rad*math.cos(2*math.pi*j/count),y+rad*math.sin(2*math.pi*j/count))
                a,b=spot(i),spot(i+1)
                w=(outer-inner)/2
                stroke(k,f"rim-{bone}-{i}",bone,"K",M[5],f"{a[0]},{a[1]},-135,{w} {b[0]},{b[1]},-135,{w}",role="body")
        spokes={"50":12,"100":8,"200":6,"500":4}[s]
        for i in range(spokes):
            theta=2*math.pi*i/spokes
            u,v=x+inner*math.cos(theta),y+inner*math.sin(theta)
            stroke(k,f"spoke-{bone}-{i}",bone,"K",M[11],f"{x},{y},-130,3 {u},{v},-135,2",role="body")
        profile(k,"hub-"+bone,bone,"W","z",M[7],f"{x},345,-161,27,27 {x},345,-107,27,27",exp=2)
    if fine:
        stroke(k,"rack-lip","frame","W",M[7],"-949,718,-102,3 -498,718,-102,3")
        stroke(k,"saddle-stitch","frame","K",M[8],"-317,963,-088,5 -236,959,-087,2")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye","head",P([(-.215,1.674+h),(-.178,1.666+h),(-.197,1.657+h)]),"black",role="texture",z=.309)

def draw(a,s):
    figure(Kit("person-pushing-bicycle",a,None),s)
def model(m,s):
    figure(Kit("person-pushing-bicycle",None,m),s)
