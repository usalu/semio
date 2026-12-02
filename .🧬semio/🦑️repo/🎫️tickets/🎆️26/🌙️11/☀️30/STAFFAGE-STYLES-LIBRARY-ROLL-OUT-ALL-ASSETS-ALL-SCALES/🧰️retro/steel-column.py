"""🏗 Upright HEB 200 column with a four-bolt foot, fillet stiffeners and a welded cap."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-70-study"
def post(s,root,nuts,weld):
    f=Fig("steel-column","🧱️components/steel-column",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,x,u,y,v,z,w,c,l):
        f.slab(tag,"column",[(x,y),(u,y),(u,v),(x,v)],z,w,c,"steel",l)
    box("base",- .15,.15,0,.020,-.13,.13,"burnt-orange-flat",1.01)
    box("web",-.085,.085,.020,2.98,-.0045,.0045,"teal-flat",1.11)
    for j,x in enumerate([-.1,.085]):box("flange-"+str(j),x,x+.015,.02,2.98,-.10,.10,"mustard-flat",1.13)
    for j,x in enumerate([-.15,.15]):
        sign=-1 if x<0 else 1
        f.slab("base-rib-"+str(j),"column",[(x,.02),(.10*sign,.02),(.10*sign,.11),(.112*sign,.095)],-.008,.008,"teal-flat","steel",1.15)
    for i,x in enumerate([-.125,.125]):
        for j,z in enumerate([-.10,.10]):
            f.path(f"anchor-{i}-{j}","column",[(x,.019,z,.015),(x,.075,z,.014)],"burnt-orange-flat","steel",1.16)
            if nuts:f.path(f"nut-{i}-{j}","column",[(x,.024,z,.021),(x,.042,z,.020)],"mustard-flat","steel",1.17,n=4)
    for i,y in enumerate(weld):box("foot-weld-"+str(i),-.082,.082,y,y+root,-.012,.012,"burnt-orange-flat",1.14)
    box("cap",-.12,.12,2.98,3,-.11,.11,"burnt-orange-flat",1.18)
    ch=decisions(("The HEB column shows two mustard flange edges around its shadowed teal web.","Die HEB-Stütze zeigt zwei ockerfarbene Flanschkanten um den verschatteten petrolfarbenen Steg."),("Four anchors and gusseted footplate fix the base; a welded cap closes the shaft.","Vier Anker und eine ausgesteifte Fußplatte fixieren den Fuß. Eine angeschweißte Kopfplatte schließt den Schaft ab."),(f"{len(weld)} transverse weld bands are visible.",f"{len(weld)} querlaufende Schweißraupen sind sichtbar."),("Individual threads are omitted.","Einzelne Gewindegänge entfallen."))
    f.write(ch,ch,{"en":"Upright HEB steel column.","de":"Stehende HEB-Stahlstütze."} if s==50 else None)
if __name__=="__main__":
    post(50,.006,True,[.02,2.974])
    post(100,.007,True,[.02,2.973])
    post(200,.009,False,[.02])
    post(500,.011,False,[])
