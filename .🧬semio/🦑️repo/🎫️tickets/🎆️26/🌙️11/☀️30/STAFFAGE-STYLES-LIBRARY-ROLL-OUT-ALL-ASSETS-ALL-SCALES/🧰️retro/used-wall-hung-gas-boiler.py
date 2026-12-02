"""♨ Strapped condensing boiler on bearers with five capped unions and concentric flue adapter."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-74-study"
def combi(s,unions,labels,knobs):
    f=Fig("used-wall-hung-gas-boiler","🧱️components/used-wall-hung-gas-boiler",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.4,-.05,.30]):
        box("runner-"+str(i),"pallet",-.6,.6,0,.022,z,z+.10,"burnt-orange-flat","pallet-pine",1.01)
        for j,x in enumerate([-.6,-.07,.46]):box("block-"+str(i)+str(j),"pallet",x,x+.14,.022,.1,z,z+.10,"mustard-flat","pallet-pine",1.02)
    for j,x in enumerate([-.6,-.07,.46]):box("transom-"+str(j),"pallet",x,x+.14,.1,.122,-.4,.4,"burnt-orange-flat","pallet-pine",1.03)
    for j,(z,w) in enumerate([(-.4,-.255),(-.203,-.103),(-.072,.072),(.103,.203),(.255,.4)]):box("deck-"+str(j),"pallet",-.6,.6,.122,.144,z,w,"mustard-flat","pallet-pine",1.04)
    for j,z in enumerate([-.23,.19]):box("bearer-"+str(j),"pallet",-.20,.20,.144,.224,z,z+.04,"burnt-orange-flat","spruce",1.06)
    f.slab("enamel-case","boiler",[(-.175,.224),(.166,.224),(.175,.239),(.175,.913),(.164,.924),(-.175,.924)],-.22,.22,"cream","painted-steel-aged",1.10)
    box("control-fascia","boiler",.175,.191,.244,.329,-.20,.20,"teal-flat","polycarbonate",1.12)
    box("lcd","boiler",.191,.192,.269,.304,-.09,.01,"mustard-flat","display-glass",1.13)
    for j,z in enumerate(knobs):f.run("selector-"+str(j),"boiler",[(.191,.2865,.012,.012,2),(.203,.2865,.011,.011,2)],"mustard-flat","polycarbonate",1.14,zc=z)
    if labels:box("service-label","boiler",.175,.176,.774,.844,-.19,-.09,"mustard-flat","paper-label",1.13)
    for j,z in enumerate([-.13,-.065,0,.065,.13]):
        f.path("capped-pipe-"+str(j),"boiler",[(-.03,.161,z,.014),(-.03,.181,z,.014),(-.03,.182,z,.010),(-.03,.224,z,.010)],"burnt-orange-flat","copper",1.11)
        if j in unions:f.path("union-"+str(j),"boiler",[(-.03,.209,z,.016),(-.03,.224,z,.016)],"mustard-flat","brass",1.12,n=5)
    box("condensate-hose","boiler",.058,.082,.154,.211,-.014,.014,"teal-flat","pe-hose",1.11)
    f.orb("drop","drip",(.07,.151,0),(.003,.005,.003),"teal-flat","condensate-water",1.12)
    f.stack("flue-collar","boiler",[(.924,0,.062,.062,2),(.949,0,.062,.062,2),(.950,0,.050,.050,2),(.995,0,.050,.05,2)],"teal-flat","flue-aluminium",1.15)
    f.stack("inner-liner","boiler",[(.95,0,.030,.030,2),(1.029,0,.030,.030,2)],"mustard-flat","polypropylene",1.16)
    box("wall-hook","bracket",-.191,-.175,.859,.904,-.19,.19,"teal-flat","galv",1.11)
    for j,z in enumerate([-.185,.135]):
        for side,sign,x in [("front",1,.175),("back",-1,-.185)]:
            p0=.605*sign;p1=.534*sign
            for name,a,y,b,v in [("foot",p0,.15,p1,.28),("leg",p1,.28,x,.924),("top",x,.924,0,.924)]:
                bone="strap-"+side+"-"+name
                f.slab(f"belt-{j}-{side}-{name}",bone,[(a,y),(b,v),(b,v+.003),(a,y+.003)],z,z+.05,"burnt-orange-flat","polyester-webbing",1.20)
            box(f"hook-{j}-{side}","pallet",p0-.007,p0+.007,.144,.162,z,z+.05,"teal-flat","steel",1.21)
    ch=decisions(("Palletised condensing boiler with its concentric adapter and five capped connections.","Palettierte Brennwerttherme mit konzentrischem Adapter und fünf verschlossenen Anschlüssen."),("Two belts form separate front and rear runs to the pallet, leaving the controls visible.","Zwei Gurte laufen vorne und hinten zur Palette. Das Bedienfeld bleibt sichtbar."),(f"{len(unions)} union nuts drawn.",f"{len(unions)} Überwurfmuttern gezeichnet."),("Fine lettering is omitted.","Kleingedruckte Beschriftungen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used wall-hung gas boiler.","de":"Gebrauchte wandhängende Gastherme."} if s==50 else None)
if __name__=="__main__":
    combi(50,[0,1,2,3,4],True,[.10,.145])
    combi(100,[0,2,4],True,[.10,.145])
    combi(200,[0,4],False,[.10,.145])
    combi(500,[],False,[.12])
