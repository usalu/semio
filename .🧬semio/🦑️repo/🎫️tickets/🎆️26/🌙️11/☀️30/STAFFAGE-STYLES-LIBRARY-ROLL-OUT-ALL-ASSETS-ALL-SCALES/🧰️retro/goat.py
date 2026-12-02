"""🐐 Cream dairy goat with arcuate horns, a hanging beard and cloven feet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-30-study"

def caprine(s,banded,face,beard):
    f=Fig("goat","🐕️animals/goat",s,pen={50:.024,100:.019,200:.015,500:.012}[s])
    f.run("lean-loin","lumbar",[(-.110,.006,.035,.034,3),(-.082,.012,.104,.091,3),(.019,-.015,.145,.12,3),(.20,-.025,.158,.128,3),(.40,-.044,.143,.121,3)],"cream","short-coat",2.0)
    f.run("rib-cage","thorax",[(.25,-.032,.142,.118,3),(.41,-.047,.167,.136,3),(.55,-.043,.171,.132,3),(.67,-.013,.151,.117,3),(.76,-.028,.105,.087,3)],"cream","short-coat",2.09)
    f.run("rising-neck","neck",[(.62,.007,.117,.099,3),(.72,.051,.131,.102,3),(.85,.143,.108,.073,3),(.963,.219,.083,.061,3),(1.01,.248,.055,.05,3)],"cream","short-coat",2.17)
    f.run("roman-nose","head",[(.963,.245,.054,.047,3),(1.015,.242,.071,.061,3),(1.069,.202,.065,.054,3),(1.121,.158,.043,.037,3),(1.165,.128,.028,.031,3)],"cream","short-coat",2.34)
    f.orb("snout","head",(1.152,.120,0),(.022,.021,.033),"brown-black","bare-skin",2.53,steps=8)
    f.slab("chin-tuft","jaw",[(1.049,.150),(1.096,.141),(1.092,.099),(1.080,.040),(1.063,.017),(1.057,.069),(1.047,.044),(1.044,.101)],-beard,beard,"burnt-orange-flat","short-coat",2.32)
    for side,sign in [("n",-1),("f",1)]:
        f.path("swept-horn-"+side,"head",[(1.045,.274,sign*.028,.024),(1.036,.327,sign*.041,.023),(1.024,.373,sign*.056,.019),(.990,.420,sign*.071,.011),(.956,.447,sign*.083,.002)],"mustard-flat","horn",2.54,slender=True)
        if banded:
            f.path("horn-band-"+side,"head",[(1.034,.330,sign*.041,.0238),(1.032,.338,sign*.044,.0230)],"burnt-orange-flat","horn",2.58,slender=True)
        f.path("blade-ear-"+side,"ear-"+side,[(1.026,.255,sign*.038,.016),(1.043,.266,sign*.089,.024),(1.052,.262,sign*.135,.023),(1.054,.253,sign*.165,.006)],"burnt-orange-flat","short-coat",2.39,slender=True)
        f.orb("pupil-"+side,"head",(1.060,.241,sign*.054),(.010,.006,.006),"brown-black","bare-skin",2.60,steps=8)
        if face:
            f.path("cheek-stripe-"+side,"head",[(1.076,.224,sign*.050,.007),(1.095,.197,sign*.047,.009),(1.133,.156,sign*.036,.005)],"mustard-flat","short-coat",2.47,slender=True)
        for leg,segments in [("h",[("thigh",.069,.050),("shank",.047,.025),("metatarsus",.025,.018)]),("f",[("humerus",.064,.047),("forearm",.043,.024),("metacarpus",.024,.017)])]:
            foot=leg+side
            for i,(tag,r,w) in enumerate(segments):
                b=tag+"-"+foot;L=f.rest[b]["length"]
                f.limb("coat-"+b,b,[(-.009,0,r*.91,r*.84,3),(.28*L,.003,r,r*.79,3),(.77*L,.003,w*1.14,w,3),(L+.009,0,w,w*.94,3)],"cream" if i<2 else "mustard-flat","short-coat",2.16 if sign<0 else 1.72)
            b="hoof-"+foot;x,y,z=f.rest[b]["o"]
            for j,off in enumerate([-.011,.011]):
                f.slab(f"claw-{foot}-{j}",b,[(x-.016,y+.008),(x+.014,y-.001),(x+.043,y-.051),(x+.047,y-.076),(x-.007,y-.075),(x-.017,y-.059)],z+off-.011,z+off+.011,"brown-black","horn",2.39)
    f.path("raised-tail-base","tail-1",[(-.048,.078,0,.026),(-.031,.118,0,.029),(-.023,.151,0,.026)],"cream","short-coat",2.11,slender=True)
    f.path("rust-tail-tip","tail-2",[(-.024,.146,0,.026),(-.010,.171,0,.025),(.007,.204,0,.009)],"burnt-orange-flat","short-coat",2.14,slender=True)
    ch=decisions(("Lean horned goat with a long chin beard.","Schlanke gehörnte Ziege mit langem Kinnbart."),("Two swept horns, blade ears, an upright tail and cloven toes.","Zwei geschwungene Hörner, spitze Ohren, aufrechter Schwanz und gespaltene Klauen."),("Coloured cheek stripes and horn bands vary with scale.","Farbige Wangenstreifen und Hornringe wechseln mit dem Maßstab."),("Individual hairs are omitted.","Einzelne Haare entfallen."))
    f.write(ch,ch,{"en":"Cream goat with amber horns.","de":"Cremefarbene Ziege mit bernsteinfarbenen Hörnern."} if s==50 else None)

if __name__=="__main__":
    caprine(50,True,True,.018)
    caprine(100,False,True,.020)
    caprine(200,False,False,.022)
    caprine(500,False,False,.025)
