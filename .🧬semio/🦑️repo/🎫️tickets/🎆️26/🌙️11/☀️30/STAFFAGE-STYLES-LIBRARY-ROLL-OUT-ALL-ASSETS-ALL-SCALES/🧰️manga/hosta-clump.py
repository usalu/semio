"""🖋️ Broad ribbed hosta leaves unfurl on arching petioles from four low shoots."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["hosta-blade","hosta-petiole"]
NOTES=text(*["Broad ribbed hosta leaves unfurl on arching petioles from four low shoots.","Breite gerippte Funkienblätter entfalten sich an bogigen Stielen aus vier niedrigen Trieben."])
DECISIONS=bilingual_decisions([["Pleated blades, pale veins and distinct stems.","Gefältelte Spreiten, helle Adern und einzelne Stiele."],["A folded blade and one midrib per large leaf.","Eine Blattfalte und Mittelrippe je großem Blatt."],["Broad leaf lobes fill the low rosette.","Breite Blattlappen füllen die niedrige Rosette."],["A digital rosette retains the outer leaves.","Eine digitale Rosette erhält die äußeren Blätter."]],["Broad ribbed hosta leaves unfurl on arching petioles from four low shoots.","Breite gerippte Funkienblätter entfalten sich an bogigen Stielen aus vier niedrigen Trieben."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basal root-plate K y/2 1 0,0,0,48,45 0,41,0,63,54 0,67,0,31,34
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    leaves=[(.291,.115),(.285,.120),(.296,.125),(.283,.120),(.291,.119),(.289,.126),(.282,.122),(.294,.126),(.287,.122),(.290,.119),(.297,.113),(.295,.113),(.301,.116),(.298,.110),(.298,.11),(.293,.116),(.302,.112),(.296,.115),(.297,.112),(.278,.106),(.280,.107),(.268,.105),(.279,.108),(.274,.107),(.267,.106)]
    for i,(l,w) in enumerate(leaves,1):
        a=f"petiole-{i:02}";b=f"blade-{i:02}";p0=k.frames[a]["o"];p1=k.frames[b]["o"]
        k.cone("petiole-"+str(i),a,"black",p0,p1,.013,.008,z=0,material=M[1],role="body")
        ink="black" if i in (2,7,10,14,18,23) else "tone-light" if i in (4,8,11,16,19,21) else "white"
        shape={"50":[(-.012,0,.24),(.08,.013,.73),(.25,.023,1),(.41,.026,.97),(.62,.020,.82),(.82,.011,.50),(1,-.002,.01)],"100":[(-.012,0,.25),(.10,.015,.78),(.29,.024,1),(.59,.020,.85),(.83,.010,.47),(1,-.002,.012)],"200":[(-.014,0,.27),(.16,.018,.88),(.36,.025,1),(.69,.017,.74),(1,-.002,.014)],"500":[(-.015,0,.28),(.21,.02,.95),(.45,.024,1),(.75,.013,.62),(1,-.002,.015)]}
        k.limb("leaf-"+str(i),b,ink,[(l*u,v,0,.006 if u<.95 else .001,w*f) for u,v,f in shape[s]],e=1.42,z=i*.08,material=M[0])
        if s=="50" or (s=="100" and i<11):
            k.limb("rib-"+str(i),b,"white" if ink=="black" else "black",[(.012,.013,0,.002,.006),(.38*l,.034,0,.002,.004),(.82*l,.017,0,.001,.001)],e=1.22,z=4,material=M[0],role="texture")
        if s=="50" and i<11:
            for tag,sg in (("l",1),("r",-1)):
                k.limb(f"vein-{i}-{tag}",b,"white" if ink=="black" else "black",[(.19*l,.030,0,.001,.003),(.48*l,.027,sg*w*.69,.001,.001)],e=1.18,z=4.1,material=M[0],role="texture")
def draw(a,s):
    figure(Kit("hosta-clump",a,None),s)
def model(m,s):
    figure(Kit("hosta-clump",None,m),s)
