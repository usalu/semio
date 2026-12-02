"""🖋️ A tall cedar carries widely separated shelves of needles above its fluted trunk."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A tall cedar carries widely separated shelves of needles above its fluted trunk.","Eine hohe Zeder trägt weit getrennte Nadeletagen über ihrem gerippten Stamm."])
DECISIONS=bilingual_decisions([["Stepped needle pads and broken bark shading.","Gestufte Nadelpolster und gebrochene Rindenschatten."],["Wide horizontal shelves end in deep ink cusps.","Breite Etagen enden in tiefen Tuschespitzen."],["Overlapping ledges expose the lower branches.","Überlappende Etagen lassen die unteren Äste frei."],["The silhouette steps inward toward a slender leader.","Die Silhouette staffelt sich zum schlanken Wipfel."]],["A tall cedar carries widely separated shelves of needles above its fluted trunk.","Eine hohe Zeder trägt weit getrennte Nadeletagen über ihrem gerippten Stamm."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    for bone,y0,y1,r,t in (("root-plate",0,.85,.66,.42),("trunk-1",.78,6.6,.43,.33),("trunk-2",6.45,12.6,.34,.25),("trunk-3",12.45,18.05,.25,.16),("leader",17.9,24.8,.17,.025)):
        k.loft(bone,bone,"black" if s=="500" else "white","y",[(0,y0,0,r,r*.91),(-.035,y1,0,t,t*.94)],e=2.2,z=0,material="cedar-bark")
        if s in ("50","100"):
            k.loft("bark-"+bone,bone,"black","y",[(r*.58,y0,r*.5,r*.45,r*.46),(t*.51,y1,t*.52,t*.46,t*.43)],e=1.6,z=1,role="texture",material="cedar-bark")
    shelves=[("w1",-5.46,7.36,1.22,3.04,2.44,1.48),("e1",5.09,8.07,-1.62,2.81,2.94,1.51),("s1",.79,9.40,-4.58,2.96,3.02,1.39),("n1",-1.38,10.45,4.38,3.07,3.01,1.55),("w2",-4.37,12.79,-1.4,2.68,2.71,1.38),("e2",4.6,13.97,1.61,2.57,2.45,1.29),("s2",1.4,16.08,-3.18,2.46,2.14,1.21),("n2",-2.2,17.4,2.59,2.23,1.99,1.19),("w3",-2.89,19.5,.61,1.91,1.85,1.1),("e3",2.57,20.83,-.90,1.76,1.72,.96),("top",.30,22.94,.2,1.62,1.75,2.06)]
    if s=="500":
        for tag,x,y,z,rx,rz,h in (("w1",-3.14,7.53,1.51,5.36,5.88,2.52),("e1",2.84,8.52,-2.16,5.06,5.44,2.7),("w2",-1.71,12.67,-.37,4.87,4.88,3.18),("e2",1.58,15.10,.44,4.45,4.11,3.42),("top",.13,20.15,0,3.38,3.27,4.85)):
            bone="plate-"+tag
            k.loft("plate-"+tag,bone,"black" if tag in ("w1","w2") else "white","y",[(x,y-.52,z,rx*.74,rz*.72),(x,y,z,rx,rz),(x-.19,y+h*.38,z-.13,rx*.78,rz*.79),(x-.25,y+h,z-.19,.28,.31)],e=2.15,z=(z+rz,x+rx,y+h),material="cedar-needles-sun")
        return
    for tag,x,y,z,rx,rz,h in shelves:
        bone="plate-"+tag
        joint=k.frames["limb-"+tag]["o"]
        k.cone("bough-"+tag,"limb-"+tag,"black",joint,(x,y+.12,z),.14 if tag!="top" else .09,.045,z=0,material="cedar-bark-upper",role="body")
        cut={"50":.81,"100":.79,"200":.75,"500":.69}[s]
        k.loft("ledge-"+tag,bone,"black","y",[(x+.12,y-.30*h,z+.03,.53*rx,.54*rz),(x,y,z,rx,rz),(x-.1,y+.21*h,z,.82*rx,.82*rz)],e=2.3,z=(z+rz,x+rx,y+.1),material="cedar-needles-shade")
        k.loft("sun-"+tag,bone,"white","y",[(x-.08,y+.07*h,z-.05,cut*rx,cut*rz),(x-.14,y+.38*h,z-.10,.87*rx,.86*rz),(x-.32,y+h,z-.13,.15*rx,.16*rz)],e=2,z=(z+rz+.01,x+rx+.01,y+h),material="cedar-needles-sun")
        if s in ("50","100"):
            k.loft("far-billow-"+tag,bone,"tone-light","y",[(x+rx*.36,y+.07*h,z+rz*.25,rx*.47,rz*.5),(x+rx*.36,y+.40*h,z+rz*.25,rx*.48,rz*.49),(x+rx*.32,y+.72*h,z+rz*.27,rx*.13,rz*.18)],e=2.1,z=(z+rz+.03,x+rx+.03,y+h+.01),material="cedar-needles-shade")
        if s=="50":
            for j,(u,v) in enumerate(((-.55,-.2),(-.25,.48),(.60,-.28))):
                k.loft(f"needle-lobe-{tag}-{j}",bone,"white","y",[(x+rx*u,y+.21*h,z+rz*v,rx*.24,rz*.28),(x+rx*u,y+.41*h,z+rz*v,rx*.30,rz*.31),(x+rx*u-.12,y+.65*h,z+rz*v,rx*.05,rz*.08)],e=1.75,z=(z+rz+.05,x+rx+.05,y+h+.02),material="cedar-needles-sun")
def draw(a,s):
    figure(Kit("atlas-cedar",a,None),s)
def model(m,s):
    figure(Kit("atlas-cedar",None,m),s)
