"""🪶 Pampas grass with eight tall plumes over a fountain of strap leaves."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-24-study"
SLUG="pampas-grass"
STALKS=[((.08,.12,.05),(.27,1.22,.17),(.44,1.88,.27),.56,.116),((.03,.12,-.07),(.09,1.3,-.17),(.13,2.02,-.24),.48,.112),((-.03,.12,.07),(-.09,1.30,.17),(-.13,2.02,.24),.48,.114),((-.08,.12,-.04),(-.27,1.22,-.16),(-.44,1.88,-.26),.54,.12),((.11,.12,-.02),(.39,1.1,-.07),(.61,1.66,-.11),.55,.117),((-.11,.12,.02),(-.39,1.1,.07),(-.61,1.66,.11),.54,.12),((.02,.12,.12),(.11,1.2,.42),(.19,1.83,.62),.56,.115),((-.02,.12,-.12),(-.11,1.20,-.42),(-.19,1.83,-.62),.56,.118)]
LEAVES=[("l1",(-.16,.10,.03),(-.62,.49,.09),(-1.09,.24,.14)),("l2",(-.11,.10,-.12),(-.45,.65,-.38),(-.83,.37,-.81)),("l3",(-.05,.10,.16),(-.24,.77,.46),(-.45,.31,.99)),("r1",(.16,.10,-.03),(.62,.49,-.09),(1.09,.24,-.14)),("r2",(.11,.10,.12),(.45,.65,.38),(.83,.37,.81)),("r3",(.05,.10,-.16),(.24,.77,-.46),(.45,.31,-.99))]


def pampas(s,spines,teeth):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.023,100:.019,200:.014,500:.009}[s])
    f.stack("tufted-mat","root-plate",[(0,0,.21,.18,3),(.065,0,.25,.225,3),(.16,0,.17,.15,3)],"brown-black","pampas-culm-mat",1)
    for i,(tag,base,kn,tip) in enumerate(LEAVES):
        for j,offset in enumerate(spines):
            x,y,z=kn;u,v,w=tip
            mid=(x*.97,y+offset,z*.97);end=(u,v+offset*.44,w)
            c="teal-flat" if (j+i)%3 else "mustard-flat"
            f.path(f"blade-base-{i}-{j}","bl-"+tag+"a",[(*base,.019),((base[0]+x)*.5,(base[1]+y)*.5+.09+offset*.38,(base[2]+z)*.5,.034),(*mid,.027)],c,"pampas-blade",1.3+i*.06,slender=True)
            f.path(f"blade-tip-{i}-{j}","bl-"+tag+"b",[(*mid,.028),((x+u)*.5,y+.105+offset,(z+w)*.5,.023),(*end,.004)],c,"pampas-blade",1.32+i*.06,slender=True)
    for i,(base,kn,head,length,width) in enumerate(STALKS,1):
        k=str(i);x,y,z=head;lean=.104*(1 if x>0 else -1)
        f.path("plume-stem-low-"+k,"culm-"+k+"a",[(*base,.016),(*kn,.011)],"mustard-flat","pampas-culm",1.8,slender=True)
        f.path("plume-stem-high-"+k,"culm-"+k+"b",[(*kn,.011),(*head,.008)],"burnt-orange-flat","pampas-culm",1.82,slender=True)
        f.stack("silky-plume-"+k,"plume-"+k,[(y,x,.010,.009,3),(y+.15*length,x+.19*lean,width*.48,width*.42,3),(y+.41*length,x+.37*lean,width*.91,width*.78,3),(y+.66*length,x+.59*lean,width,width*.83,3),(y+.82*length,x+.76*lean,width*.72,width*.57,3),(y+length,x+lean,.012,.010,2)],"cream" if i%3 else "mustard-flat","pampas-plume",2.0+i*.055,zc=z)
        for j,t in enumerate(teeth):
            px=x+t*lean;py=y+t*length
            f.slab(f"plume-streak-{i}-{j}","plume-"+k,[(px-.057,py-.034),(px-.059,py+.001),(px+.030,py+.077),(px+.060,py+.079),(px+.013,py+.017)],z+.61*width,z+.70*width,"mustard-flat" if i%3 else "cream","pampas-plume",2.49)
    ch=decisions(("Pampas grass with ivory feather plumes on tall ochre culms.","Pampasgras mit elfenbeinfarbenen Federwedeln an hohen ockerfarbenen Halmen."),("Eight upright flower heads stand over a low fountain of arched leaves.","Acht aufrechte Blütenstände überragen einen niedrigen Fächer gebogener Blätter."),(f"{len(spines)} blades per fan and {len(teeth)} feather streaks per plume.",f"{len(spines)} Blätter je Fächer und {len(teeth)} Federstriche je Wedel."),("Fine silky hairs are omitted.","Einzelne Seidenhaare entfallen."))
    f.write(ch,ch,{"en":"Eight feathery pampas plumes over a wide leaf fountain.","de":"Acht fedrige Pampaswedel über einem breiten Blattfächer."} if s==50 else None)


if __name__=="__main__":
    pampas(50,[-.17,-.09,-.01,.07,.15,.23],[.25,.39,.53,.67,.78])
    pampas(100,[-.13,-.04,.06,.15,.23],[.31,.48,.66])
    pampas(200,[-.09,.05,.19],[.42,.65])
    pampas(500,[-.025,.15],[])
