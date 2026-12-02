"""🥁 Covered copper orchestral timpani with independent tuning pedals and felt mallets."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-50-study"
def kettles(s,rods,spiders,stitch):
    f=Fig("used-timpani-pair","🪑️objects/used-timpani-pair",s,pen={50:.013,100:.010,200:.007,500:.005}[s])
    for tag,z,r,coverRadius,bottom,wheelRadius,pedalFront in [("a",.463,.3745,.4585,.440,.444,-.527),("b",-.5015,.336,.420,.480,.405,-.485)]:
        b="drum-"+tag;h="hoop-"+tag;c="cover-"+tag
        for j in range(3):
            a=math.tau*j/3;xx=wheelRadius*math.cos(a);zz=z+wheelRadius*math.sin(a)
            ww="wheel-"+tag+"-"+str(j+1);cast="castor-"+tag+"-"+str(j+1)
            f.orb(ww,ww,(xx-.030,.037,zz),(.037,.037,.014),"brown-black","rubber",1.02)
            f.path(cast,cast,[(xx-.030,.037,zz,.010),(xx,.090,zz,.013)],"mustard-flat","chrome-steel",1.05)
            f.path(f"tripod-{tag}-{j}",b,[(xx,.093,zz,.018),(xx*.68,.132,z+(zz-z)*.68,.020),(0,.164,z,.030)],"teal-flat","cast-iron",1.09)
        f.turned(tag+"-base",b,[(.032,0),(.032,.067),(.072,.070),(.081,.046),(.30,.021),(.32,.021),(.32,0)],"teal-flat","cast-iron",1.11)
        H=.840-bottom
        shape=[(bottom-.105,0),(bottom-.105,r*.10),(bottom-.105+H*.09,r*.41),(bottom-.105+H*.27,r*.67),(bottom-.105+H*.51,r*.86),(bottom-.105+H*.78,r*.965),(.735,r),(.735,r-.007),(bottom-.105+H*.51,r*.84),(bottom-.105+H*.27,r*.65),(bottom-.105+.010,0)]
        f.turned(tag+"-hammered-copper",b,shape,"burnt-orange-flat","copper",1.23)
        f.turned(tag+"-skin",h,[(.007,0),(.007,r-.002),(.009,r-.002),(.009,0)],"cream","pet-film",1.27)
        f.turned(tag+"-hoop",h,[(-.032,r+.004),(-.032,r+.030),(-.005,r+.030),(0,r+.020),(0,r+.002)],"mustard-flat","chrome-steel",1.30)
        for j in range(rods):
            a=(j+.37)*math.tau/rods;x=(r+.016)*math.cos(a);zz=z+(r+.016)*math.sin(a)
            f.path(f"tuning-rod-{tag}-{j}",b,[(x*.89,.608,z+(zz-z)*.89,.005),(x,.846,zz,.005)],"mustard-flat","chrome-steel",1.33)
            f.orb(f"lug-{tag}-{j}",h,(x,.85,zz),(.014,.019,.014),"teal-flat","aluminium",1.35)
        for j in range(spiders):
            a=j*math.tau/spiders
            f.path(f"spider-{tag}-{j}",b,[(0,.389,z,.010),(.76*r*math.cos(a),.493,z+.76*r*math.sin(a),.010)],"mustard-flat","aluminium",1.18)
        f.slab(tag+"-pedal","pedal-"+tag,[(pedalFront,.047),(pedalFront+.065,.044),(-.089,.108),(-.092,.131),(pedalFront+.025,.067)],z-.05,z+.05,"burnt-orange-flat","cast-iron",1.19)
        f.stack(tag+"-padded-crown",c,[(.878,0,coverRadius-.012,coverRadius-.012,2),(.890,0,coverRadius-.018,coverRadius-.018,2)],"teal-flat","padded-nylon",1.48,zc=z)
        for j in range(12):
            aa=j*math.tau/12;bb=(j+1)*math.tau/12
            arc=[(r1*math.cos(a),r1*math.sin(a)) for r1,a in [(coverRadius,aa),(coverRadius,(aa+bb)/2),(coverRadius,bb),(coverRadius-.008,bb),(coverRadius-.008,(aa+bb)/2),(coverRadius-.008,aa)]]
            f.board(f"cover-skirt-{tag}-{j}",c,arc,0,.088,"teal-flat","padded-nylon",1.49)
        mal="mallet-"+tag
        f.path("hickory-"+tag,mal,[(-.200,.896,z+.100,.006),(.148,.909,z+.100,.006)],"mustard-flat","hickory",1.56)
        f.orb("felt-"+tag,mal,(.155,.909,z+.100),(.019,.019,.019),"cream","felt",1.58)
        if stitch:
            f.path("cover-seam-"+tag,c,[(-.28,.890,z-.168,.002),(.241,.890,z-.168,.002)],"mustard-flat","padded-nylon",1.52)
    ch=decisions(("Pair of covered 29- and 26-inch orchestral timpani, with felt mallets on top.","Paar abgedeckter 29- und 26-Zoll-Orchesterpauken mit Filzschlägeln auf den Hauben."),("Their asymmetric copper kettles, three-wheel frames and long pedals remain independent.","Die unterschiedlich großen Kupferkessel, dreirädrigen Gestelle und langen Pedale bleiben voneinander unabhängig."),(f"{rods} tuning rods per kettle.",f"{rods} Stimmstangen je Kessel."),("Individual hammer dimples are omitted.","Einzelne Hammerschlagdellen entfallen."))
    f.write(ch,ch,{"en":"Used pair of balanced-action timpani.","de":"Gebrauchtes Paar Balancepedalpauken."} if s==50 else None)
if __name__=="__main__":
    kettles(50,8,4,True)
    kettles(100,6,4,True)
    kettles(200,4,3,False)
    kettles(500,3,2,False)
