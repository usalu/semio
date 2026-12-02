"""🖋️ A stand of slender jointed reeds carries leaning feathery flowerheads over pointed blades."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A stand of slender jointed reeds carries leaning feathery flowerheads over pointed blades.","Schlanke gegliederte Schilfhalme tragen geneigte federige Rispen über spitzen Blättern."])
DECISIONS=bilingual_decisions([["Open plume branches and single sharp blade folds.","Offene Rispenzweige und scharfe Blattfalten."],["Panicles above paired lance leaves.","Rispen über paarigen Lanzettblättern."],["Dark seedheads alternate with white leaves.","Dunkle Samenstände wechseln mit hellen Blättern."],["Silhouette of the tallest stems and bending leaves.","Umriss der höchsten Halme und überhängenden Blätter."]],["A stand of slender jointed reeds carries leaning feathery flowerheads over pointed blades.","Schlanke gegliederte Schilfhalme tragen geneigte federige Rispen über spitzen Blättern."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    profile(k,"litter","root-plate","K","y","reed-litter","0,3,0,350,330 0,48,0,312,290",exp=1.8)
    culms=[(1,.21,.08,.36,2.4,.15,.51,2.76,.18),(2,-.10,-.12,-.02,2.67,-.18,.06,3.0,-.22),(3,.08,.18,.01,2.66,.26,-.04,2.97,.28),(4,-.30,.09,-.42,2.39,.14,-.56,2.77,.18),(5,.38,-.27,.49,2.27,-.32,.62,2.62,-.33),(6,-.38,-.21,-.51,2.28,-.30,-.61,2.59,-.34),(7,.13,.36,.25,2.51,.49,.33,2.88,.53),(8,-.18,.30,-.29,2.42,.39,-.37,2.78,.44),(9,0,-.36,0,2.53,-.48,.06,2.86,-.52)]
    for i,x,z,tx,h,tz,ex,peak,ez in culms:
        if s=="500" and i not in (2,4,5,7,9):continue
        a=f"culm-{i}a";b=f"culm-{i}b";head=f"panicle-{i}";j=k.frames[b]["o"]
        k.loft("culm-a"+str(i),a,"black","y",[(x,.015,z,.018,.016),(*j,.012,.012)],e=2,z=(z,x,j[1]),material="reed-culm")
        k.loft("culm-b"+str(i),b,"black","y",[(*j,.012,.012),(tx,h,tz,.009,.009)],e=2,z=(tz,tx,h),material="reed-culm")
        k.loft("head"+str(i),head,"black" if i%2 else "tone-light","y",[(tx,h,tz,.015,.013),(tx+.29*(ex-tx),h+.12,tz,.072,.052),(ex-.012,peak-.08,ez,.044,.036),(ex,peak,ez,.003,.003)],e=1.63,z=(ez+.08,ex+.08,peak),material="reed-panicle")
        tipx=(.77,.48,-.46,-.77,.787,-.78,.68,-.65,.45)[i-1];tipz=(.32,-.61,.64,.31,-.58,-.54,.687,.64,-.687)[i-1]
        fans=[(1.05,tipx,1.87,tipz)]
        if s!="500":fans.append((1.51,x-(tipx-x)*.67,2.14,z-(tipz-z)*.61))
        if s in ("50","100"):fans.append((.70,x+(tipx-x)*.77,1.36,z-(tipz-z)*.69))
        if s=="50":fans.append((1.73,x+(tipx-x)*.68,2.18,z+(tipz-z)*.83))
        for jx,(y0,xx,yy,zz) in enumerate(fans):
            k.loft(f"blade-{i}-{jx}",a if jx%2==0 else b,"white","y",[(x,y0,z,.006,.008),((x+xx)*.5,(y0+yy)*.5+.09,(z+zz)*.5,.047,.028),(xx,yy,zz,.002,.003)],e=1.15,z=(max(z,zz)+.04,max(x,xx)+.04,yy),material="reed-leaf")
        if s=="50":
            for jx,(u,v) in enumerate(((-.082,.04),(.09,.02),(.04,-.06))):
                k.cone(f"awn-{i}-{jx}",head,"black",(tx,h+.11,tz),(ex+u,peak-.07,ez+v),.010,.002,z=(ez+.10,ex+.10,peak),material="reed-panicle")
def draw(a,s):
    figure(Kit("common-reed",a,None),s)
def model(m,s):
    figure(Kit("common-reed",None,m),s)
