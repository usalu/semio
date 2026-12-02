"""🌵 Five curved arms, accordion fluting and pale areoles of a saguaro."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-26-study"
SLUG="saguaro-cactus"
ARMS=[(.75,3.83,.35,6.89,.181),(-.78,4.39,.41,7.40,.177),(.16,4.97,-.75,7.33,.171),(.02,5.91,.70,7.37,.166),(-.48,6.74,-.41,7.37,.13)]

def column(s,angles,spots,arm_lines):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.044,100:.034,200:.024,500:.016}[s])
    for b,a,end,w,v in [("trunk-1",0,3.05,.26,.25),("trunk-2",2.99,6.05,.251,.235),("trunk-3",5.99,8.65,.238,.211),("crown",8.59,10,.211,.021)]:
        cap=b=="crown"
        f.stack("succulent-"+b,b,[(a,0,w,w*.96,3),(a+(end-a)*.64,0,w*.97,w*.94,3),(end-(.1 if cap else .035),0,v*2.7 if cap else v,v*2.6 if cap else v*.97,3),(end,0,v,v*.97,3)],"teal-flat","saguaro-stem",2)
        for j,t in enumerate(angles):
            cs=math.cos(t);sn=math.sin(t)
            f.path(f"flute-{b}-{j}",b,[(cs*w*.95,a+.018,sn*w*.94,.019),(cs*w*.93,a+(end-a)*.62,sn*w*.92,.022),(cs*v*.95,end-.028,sn*v*.93,.013)],"mustard-flat","saguaro-stem",2.2,slender=True)
    for i,(x,h,z,tip,r) in enumerate(ARMS,1):
        bone="arm-"+str(i)+"-"
        for a,b in zip("abcde","bcdef"):
            here=f.rest[bone+a]["o"];end=f.rest[bone+b]["o"]
            f.path(f"elbow-{i}-{a}",bone+a,[(*here,r),(*end,r*.99)],"teal-flat","saguaro-stem",1.3,slender=True)
        f.stack("upturned-arm-"+str(i),bone+"f",[(h-.025,x,r,r,3),(tip-.30,x,r*.98,r*.97,3),(tip-.10,x,r*.85,r*.86,3),(tip,x,r*.23,r*.22,3)],"teal-flat","saguaro-stem",2.1,zc=z)
        for j,dx in enumerate(arm_lines):
            f.path(f"arm-flute-{i}-{j}",bone+"f",[(x+r*dx,h+.03,z+r*.83,.015),(x+r*dx,tip-.21,z+r*.83,.017),(x+r*dx*.80,tip-.09,z+r*.72,.012)],"mustard-flat","saguaro-stem",2.3,slender=True)
    for j,y in enumerate(spots):
        bone="trunk-1" if y<3 else "trunk-2" if y<6 else "trunk-3" if y<8.6 else "crown"
        f.orb("wool-areole-"+str(j),bone,(.074 if j%2 else -.085,y,.22),(.031,.050,.024),"cream","saguaro-areole-wool",2.5,steps=8)
    ch=decisions(("Tall Sonoran cactus with five distinct elbowed arms.","Hoher Sonora-Kaktus mit fünf deutlich gekrümmten Armen."),("Fluted columns rise to rounded growing tips.","Gerippte Säulen steigen zu runden Triebspitzen auf."),(f"{len(angles)} marked trunk ribs and {len(spots)} woolly areoles.",f"{len(angles)} gezeichnete Stammrippen und {len(spots)} wollige Areolen."),("Individual spines are omitted.","Einzelne Dornen entfallen."))
    f.write(ch,ch,{"en":"Ribbed saguaro with ochre highlights and woolly spots.","de":"Gerippter Saguaro mit ockerfarbenen Lichtern und wolligen Punkten."} if s==50 else None)

if __name__=="__main__":
    column(50,[.32,1.22,2.13,3.03,4.0,5.11],[.68,1.22,1.78,2.30,2.88,3.43,4.02,4.65,5.21,5.79,6.37,7,7.62,8.21,8.82],[-.47,.38])
    column(100,[.45,1.45,2.54,4.39],[1.1,2.16,3.19,4.23,5.24,6.34,7.35,8.41],[-.34,.38])
    column(200,[.60,1.86,3.82],[2.25,4.29,6.24,8.28],[.26])
    column(500,[1.34,3.92],[],[])
