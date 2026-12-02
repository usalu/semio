"""🛌 A patchwork coverlet, cream pillow and rust-haired sleeper."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-12-study"
SLUG="sleeping-person"


def night(s,columns,row_centres,accent,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    f.stack("pillow","pillow",[(.461,.271,.185,.359,4),(.505,.27,.198,.398,4),(.566,.274,.181,.373,4),(.588,.274,.146,.309,3)],"cream","duvet-cover",1,role="detail")
    f.orb("face","head",(.361,.61,0),(.116,.091,.076),"cream","skin",3,role="detail",steps=n+3)
    f.orb("hair","head",(.313,.595,0),(.079,.097,.083),"burnt-orange-flat","hair",3.1,steps=n+3)
    f.run("pyjama-top","torso",[(.461,.549,.063,.078,3),(.556,.55,.09,.16,3),(.843,.536,.098,.136,3),(.986,.543,.089,.129,3)],"teal-flat","cotton-underwear",2)
    f.limb("pyjama-shorts","pelvis",[(-.074,0,.099,.131,3),(.106,0,.099,.134,3)],"burnt-orange-flat","cotton-underwear",2)
    for side,sign in (("l",1),("r",-1)):
        rank=2.2 if sign>0 else 2.4
        for part,end,base,finish,ink,mat in [
            ("thigh",.403,.077,.055,"cream","skin"),("shank",.421,.054,.037,"cream","skin"),
            ("arm",.318,.058,.043,"teal-flat","cotton-underwear"),("forearm",.251,.044,.031,"cream","skin"),("hand",.159,.038,.021,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if ink=="cream" else "body",flat=.72 if part=="hand" else 1)
        f.limb("foot-"+side,"foot-"+side,[(-.037,-.009,.047,.044,3),(.041,-.013,.051,.05,3),(.149,-.021,.031,.047,3)],"cream","skin",rank,role="detail")
        f.limb("toes-"+side,"toe-"+side,[(-.013,.017,.024,.044,3),(.063,.015,.017,.031,3)],"cream","skin",rank,role="detail")
        if s<=100:
            f.path("eyelid-"+side,"head",[(.351,.682,sign*.044,.006),(.374,.69,sign*.043,.006),(.385,.691,sign*.037,.005)],"brown-black","skin",3.3,slender=True)
    pattern=["teal-flat","mustard-flat","burnt-orange-flat","teal-flat"]
    for i,(r,x,half_x) in enumerate(row_centres):
        for j,(c,z,half_z) in enumerate(columns):
            bone="quilt-"+str(r)+"-"+str(c)+"-1"
            colour=pattern[(i+2*j+(1 if i%3==0 else 0))%4]
            f.stack("patch-"+str(r)+"-"+str(c),bone,[(.429,x,half_x,half_z,5),(.452,x,half_x,half_z,5),(.469,x,half_x*.92,half_z*.92,4)],colour,"duvet-cover",(5,5,5),zc=z)
            if accent and (i+j)%4==0:
                f.stack("stitch-"+str(r)+"-"+str(c),bone,[(.47,x,.027,.02,3),(.474,x,.027,.02,3)],"cream","duvet-cover",5.2,zc=z,role="detail")
    for side,z in (("n",-.512),("f",.539)):
        f.run("folded-hem-"+side,"duvet",[(.596,.423,.072,.013,4),(1.151,.425,.073,.014,4),(1.81,.423,.069,.013,4)],"teal-flat","duvet-cover",4.9,zc=z)
    ch=decisions(("Rust-haired sleeper beneath a patchwork quilt on a broad cream pillow.","Rothaarige schlafende Person unter einer Patchworkdecke auf einem breiten cremefarbenen Kissen."),("The quilt patches ride the authored cloth joints, leaving the face and feet visible.","Die Deckenfelder folgen den Stoffgelenken, Gesicht und Füsse bleiben sichtbar."),(f"The quilt contains {len(row_centres)*len(columns)} coloured patches.",f"Die Decke trägt {len(row_centres)*len(columns)} Farbfelder."),("Fine quilting stitches, hair strands and individual toes are omitted.","Feine Steppstiche, Haarsträhnen und einzelne Zehen entfallen."))
    f.write(ch,ch,{"en":"A retro textile study with gold, teal and vermilion patchwork.","de":"Retro-Textilstudie mit Patchwork in Gold, Petrol und Zinnober."} if s==50 else None)


if __name__=="__main__":
    fine_rows=[(1,.667,.077),(2,.819,.077),(3,.971,.077),(4,1.123,.077),(5,1.275,.077),(6,1.427,.077),(7,1.579,.077),(8,1.732,.08)]
    fine_cols=[(1,-.446,.078),(2,-.297,.078),(3,-.148,.078),(4,0,.078),(5,.148,.078),(6,.297,.078),(7,.446,.078)]
    night(50,fine_cols,fine_rows,True,4)
    night(100,[(1,-.392,.132),(3,-.13,.132),(5,.13,.132),(7,.392,.132)],fine_rows,False,3)
    night(200,[(1,-.384,.14),(3,-.128,.14),(5,.128,.14),(7,.384,.14)],[(1,.742,.155),(3,1.043,.155),(5,1.346,.155),(7,1.656,.157)],False,2)
    night(500,[(2,-.346,.178),(4,0,.178),(6,.346,.178)],[(2,.799,.209),(5,1.207,.209),(8,1.611,.202)],False,1)
