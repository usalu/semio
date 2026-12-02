"""🌾 Reedbed with tapered marsh blades and rust-coloured feather panicles."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-18-study"
SLUG="common-reed"
REEDS=[(1,.25,.10,.39,2.43,.13,1.45,.92),(2,-.05,-.15,0,2.66,-.19,1.60,1.0),(3,.05,.2,0,2.66,.25,1.60,1.0),
       (4,-.28,.05,-.42,2.41,.06,1.45,.9),(5,.36,-.26,.49,2.26,-.33,1.35,.85),(6,-.4,-.22,-.53,2.26,-.28,1.35,.85),
       (7,.15,.36,.25,2.51,.46,1.50,.95),(8,-.2,.32,-.3,2.38,.41,1.42,.90),(9,0,-.38,0,2.48,-.48,1.5,.92)]


def marsh(s,blades,plumes):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("marsh-litter","root-plate",[(.002,0,.49,.43,3),(.056,-.015,.48,.42,3)],"burnt-orange-flat","reed-litter",1)
    for i,bx,bz,x,y,z,la,lb in REEDS:
        base=f"culm-{i}a";tip=f"culm-{i}b"
        for k,bone,length,r in [("lower",base,la,.018),("upper",tip,lb,.013)]:
            f.turned(f"stem-{i}-{k}",bone,[(0,0),(0,r),(length,r*.73),(length,0)],"mustard-flat","reed-culm",2+i*.05)
        for j,(at,side) in enumerate(blades):
            frac=at/2.5;origin=bx+(x-bx)*frac;depth=bz+(z-bz)*frac
            ahead=side*(.35 if i not in (5,6) else .25);lateral=(-1 if (i+j)%2 else 1)*(.19 if i in (7,9) else .21)
            f.path(f"blade-vein-{i}-{j}",base if at<la else tip,[(origin,at,depth,.016),(origin+ahead*.58,at+.18,depth+lateral*.5,.014),(origin+ahead,at+.14,depth+lateral,.005)],"teal-flat","reed-leaf",2.5,slender=True)
            f.run(f"reed-blade-{i}-{j}",base if at<la else tip,[(origin,at,.013,.017,2),(origin+.46*ahead,at+.153,.03,.044,2),(origin+.78*ahead,at+.177,.024,.038,2),(origin+ahead,at+.14,.006,.008,2)],"teal-flat","reed-leaf",2.6,zc=depth+lateral*.68)
        pan="panicle-"+str(i)
        f.limb("seed-head-"+str(i),pan,[(0,0,.02,.023,2),(.07,.013,.061,.05,2),(.16,.026,.067,.053,2),(.24,.037,.047,.039,2),(.34,.056,.008,.009,2)],"burnt-orange-flat","reed-panicle",3.15+i*.06)
        for j,t in enumerate(plumes):
            f.limb(f"plume-{i}-{j}",pan,[(t,0,.016,.018,2),(t+.038,.032,.024,.032,2),(t+.063,.067,.008,.012,2)],"mustard-flat","reed-panicle",3.2+i*.06)
    ch=decisions(("Common reed clump with ochre canes and feather-shaped rust seed heads.","Schilfhorst mit ockerfarbenen Halmen und federförmigen rostroten Rispen."),("Nine rooted stalks carry alternating ribbon leaves and individual wind-bent panicles.","Neun bewurzelte Halme tragen wechselständige Bandblätter und einzeln bewegliche Rispen."),(f"{len(blades)} leaf blades and {len(plumes)} plume accents per stalk remain.",f"{len(blades)} Blattspreiten und {len(plumes)} Rispenakzente je Halm bleiben sichtbar."),("Minute spikelets and broken litter stems are omitted.","Winzige Ährchen und gebrochene Streuhalme entfallen."))
    f.write(ch,ch,{"en":"Marsh reed print in straw, petrol and rust.","de":"Schilfdruck in Strohgelb, Petrol und Rost."} if s==50 else None)


if __name__=="__main__":
    marsh(50,[(.36,-1),(.67,1),(.99,-1),(1.32,1),(1.67,-1),(1.99,1)],[.035,.112,.187])
    marsh(100,[(.45,-1),(.87,1),(1.23,-1),(1.65,1),(1.98,-1)],[.068,.165])
    marsh(200,[(.61,-1),(1.12,1),(1.64,-1),(1.99,1)],[.13])
    marsh(500,[(.78,-1),(1.38,1),(1.96,-1)],[])
