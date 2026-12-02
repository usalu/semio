"""🌡 Six-metre dismantled radiant strip with insulated tray, crossheads and clipped hanging eyes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-73-study"
def ceiling(s,seams,eyes,label):
    f=Fig("used-radiant-ceiling-strip","🧱️components/used-radiant-ceiling-strip",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,x in enumerate([.55,2.95,5.35]):box("bearer-"+str(i),"bearers",x,x+.10,0,.1,-.55,.55,"mustard-flat","softwood",1.01)
    box("radiant-tray","panel",0,6,.1,.1015,-.45,.45,"cream","coated-steel",1.08)
    for j,z in enumerate([-.45,.447]):box("folded-side-"+str(j),"panel",0,6,.101,.15,z,z+.003,"cream","coated-steel",1.14)
    for j,x in enumerate([0,5.997]):box("end-return-"+str(j),"panel",x,x+.003,.101,.15,-.45,.45,"cream","coated-steel",1.14)
    for j,z in enumerate([-.3375,-.1125,.1125,.3375]):f.run("tube-"+str(j),"panel",[(.079,.115,.014,.014,2),(5.921,.115,.014,.014,2)],"teal-flat","steel-tube",1.09,zc=z)
    box("insulating-blanket","panel",.1,5.9,.1015,.1413,-.447,.447,"mustard-flat","mineral-wool",1.12)
    for j,x in enumerate(seams):box("butt-joint-"+str(j),"panel",x,x+.009,.1413,.1418,-.443,.443,"burnt-orange-flat","mineral-wool",1.13)
    for j,(x,z) in enumerate([(.079,.30),(5.921,-.30)]):
        f.path("header-"+str(j),"panel",[(x,.122,-.4,.0212),(x,.122,.4,.0212)],"teal-flat","steel-tube",1.12)
        f.path("water-neck-"+str(j),"panel",[(x,.123,z,.018),(x,.20,z,.018)],"burnt-orange-flat","steel",1.16)
        f.path("blank-"+str(j),"panel",[(x,.20,z,.022),(x,.215,z,.022)],"mustard-flat","steel",1.17,n=5)
    for j,x in enumerate([.75,2.25,3.75,5.25]):
        box("suspension-traverse-"+str(j),"panel",x-.02,x+.02,.15,.17,-.47,.47,"teal-flat","galvanised-steel",1.15)
        for k,z in enumerate([-.46,.46]):
            box("eye-base-"+str(j)+str(k),"panel",x-.008,x+.008,.17,.201,z-.009,z+.009,"burnt-orange-flat","steel",1.16)
            if eyes:f.path("cut-link-"+str(j)+str(k),"panel",[(x,.200,z-.009,.004),(x,.220,z-.008,.004),(x,.221,z+.009,.004),(x,.206,z+.009,.004)],"mustard-flat","steel",1.17)
            else:box("eye-tip-"+str(j)+str(k),"panel",x-.004,x+.004,.20,.225,z-.008,z+.008,"mustard-flat","steel",1.17)
    if label:box("type-label","panel",.16,.33,.111,.14,-.452,-.449,"teal-flat","aluminium",1.18)
    ch=decisions(("White radiant tray carries four water tubes under a mineral-wool blanket.","Die weiße Strahlplatte trägt vier Wasserrohre unter einer Mineralwollauflage."),("Four hanging traverses, cut eyes and two capped headers remain with the stripped panel.","Vier Abhängetraversen, gekappte Ösen und zwei verschlossene Sammler verbleiben am ausgebauten Element."),(f"{len(seams)} visible blanket joints.",f"{len(seams)} sichtbare Mattenstöße."),("Foil wrinkles are omitted.","Folienfalten entfallen."))
    f.write(ch,ch,{"en":"Used radiant ceiling heating strip.","de":"Gebrauchte Deckenstrahlplatte."} if s==50 else None)
if __name__=="__main__":
    ceiling(50,[1.27,2.74,4.30,5.48],True,True)
    ceiling(100,[1.33,2.79,4.37],True,True)
    ceiling(200,[1.65,4.32],False,True)
    ceiling(500,[3.12],False,False)
