"""🌡 Used pellet boiler with integral hopper, suction cyclone, paired transport straps and top sling."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-72-study"
def pellet(s,coil,ratchet,plate):
    f=Fig("used-pellet-boiler","🧱️components/used-pellet-boiler",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,x in enumerate([-.4,-.05,.30]):
        box("runner-"+str(j),"pallet",x,x+.10,0,.022,-.6,.6,"burnt-orange-flat","spruce-weathered",1.01)
        for k,z in enumerate([-.6,-.0725,.455]):box("block-"+str(j)+str(k),"pallet",x,x+.10,.022,.1,z,z+.145,"mustard-flat","chipboard-block",1.02)
    for k,z in enumerate([-.6,-.0725,.455]):box("crossrail-"+str(k),"pallet",-.4,.4,.10,.122,z,z+.145,"burnt-orange-flat","spruce-weathered",1.03)
    for j,x in enumerate([-.4,-.22,-.073,.115,.255]):box("deck-"+str(j),"pallet",x,x+.145,.122,.144,-.6,.6,"mustard-flat","spruce-weathered",1.04)
    for i,x in enumerate([-.35,.31]):
        for j,z in enumerate([-.47,.43]):box("foot-"+str(i)+str(j),"boiler",x,x+.04,.144,.174,z,z+.04,"teal-flat","galvanised-steel",1.06)
    box("plinth","boiler",-.36,.36,.174,.214,-.49,.49,"teal-flat","galvanised-steel",1.08)
    box("boiler-case","boiler",-.375,.375,.214,1.194,-.50,.10,"burnt-orange-flat","powder-coat-faded",1.10)
    box("day-hopper","boiler",-.375,.375,.214,1.194,.10,.50,"mustard-flat","powder-coat-faded",1.11)
    box("hopper-lid","boiler",-.375,.375,1.194,1.214,.10,.50,"cream","galvanised-steel",1.13)
    for j,(y,v,z,w) in enumerate([(.70,1.12,-.44,.04),(.29,.53,-.42,.02)]):
        box("service-door-"+str(j),"boiler",.375,.405 if j==0 else .395,y,v,z,w,"teal-flat","enamel-black",1.14)
        h=v-.07;f.path("handle-"+str(j),"boiler",[(.425,h,z+.05,.011),(.425,h,z+.23,.011)],"mustard-flat","galvanised-steel",1.16)
    f.run("sight-port","boiler",[(.405,.93,.025,.025,2),(.410,.93,.024,.024,2)],"mustard-flat","borosilicate",1.16,zc=-.20)
    box("control-rail","boiler",.375,.39,1.135,1.185,-.40,.02,"cream","polymer-housing",1.17)
    if plate:box("lcd","boiler",.39,.392,1.147,1.173,-.30,-.18,"teal-flat","polycarbonate",1.18)
    f.stack("flue-spigot","boiler",[(1.194,-.25,.069,.069,2),(1.205,-.25,.065,.065,2),(1.314,-.25,.065,.065,2)],"teal-flat","steel-sooted",1.17,zc=-.20)
    f.run("extractor","boiler",[(-.505,.92,.055,.055,2),(-.435,.92,.057,.055,2),(-.375,.92,.075,.075,2)],"teal-flat","cast-aluminium",1.15,zc=-.08)
    f.stack("cyclone","boiler",[(1.214,-.12,.041,.041,2),(1.270,-.12,.085,.085,2),(1.325,-.12,.120,.120,2),(1.384,-.12,.12,.12,2)],"teal-flat","cast-aluminium",1.19,zc=.29)
    f.stack("suction-motor","boiler",[(1.384,-.12,.069,.069,2),(1.442,-.12,.069,.069,2),(1.454,-.12,.056,.056,2)],"burnt-orange-flat","polymer-housing",1.20,zc=.29)
    f.path("suction-hose","boiler",[(-.20,1.33,.29,.030),(-.38,1.33,.29,.030),(-.42,1.299,.29,.030),(-.42,1.05,.29,.030)],"mustard-flat","pvc-spiral",1.21)
    for j,y in enumerate(coil):f.stack("spiral-rib-"+str(j),"boiler",[(y,-.42,.031,.031,2),(y+.006,-.42,.031,.031,2)],"burnt-orange-flat","pvc-spiral",1.22,zc=.29)
    for side,z,h in [("r",-.475,1.196),("l",.455,1.216)]:
        for end,x,v in [("front",.375,.377),("back",-.377,-.375)]:
            b="strap-"+side+"-"+end
            box(b+"-leg",b,x,v,.144,h,z-.025,z+.025,"teal-flat","polyester-webbing",1.23)
            box(b+"-top",b+"-top",0 if end=="front" else -.377,.377 if end=="front" else 0,h-.002,h,z-.025,z+.025,"teal-flat","polyester-webbing",1.24)
        if ratchet:box("catch-"+side,"strap-"+side+"-ratchet",.376,.39,.57,.64,z-.030,z+.030,"mustard-flat","alloy-steel",1.25)
    for j,(b,x,u,z) in enumerate([("sling-front",-.211,.231,-.085),("sling-back",-.231,.211,-.115)]):box("sling-chain-"+str(j),b,x,u,1.194,1.216,z-.009,z+.009,"mustard-flat","alloy-steel",1.19)
    ch=decisions(("Palletised pellet boiler flanks its day hopper and suction cyclone.","Der palettierte Pelletkessel steht neben seinem Tagesbehälter mit Saugzyklon."),("Two ratchet belts pass across the separate top panels. A laid-down chain sling follows its lifting rig.","Zwei Zurrgurte laufen über die getrennten Deckel. Eine abgelegte Anschlagkette folgt der Aufhängung."),(f"{len(coil)} ridges mark the cut suction hose.",f"{len(coil)} Rippen kennzeichnen den gekappten Saugschlauch."),("Fine casing screws are omitted.","Kleine Gehäuseschrauben entfallen."))
    f.write(ch,ch,{"en":"Used palletised pellet boiler.","de":"Gebrauchter Pelletkessel auf Palette."} if s==50 else None)
if __name__=="__main__":
    pellet(50,[1.07,1.10,1.13,1.16,1.19,1.22,1.25,1.28],True,True)
    pellet(100,[1.09,1.14,1.19,1.24,1.28],True,True)
    pellet(200,[1.11,1.19,1.27],True,True)
    pellet(500,[],False,False)
