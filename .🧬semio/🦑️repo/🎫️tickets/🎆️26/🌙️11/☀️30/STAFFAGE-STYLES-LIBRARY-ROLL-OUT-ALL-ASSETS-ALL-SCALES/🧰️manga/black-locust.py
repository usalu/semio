"""🖋️ An irregular, open crown balances on crooked limbs with strings of white flowers under the compound leaves."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["An irregular, open crown balances on crooked limbs with strings of white flowers under the compound leaves.","Eine unregelmäßige offene Krone sitzt auf krummen Ästen mit weißen Blütentrauben unter dem gefiederten Laub."])
DECISIONS=bilingual_decisions([["Crooked scaffold, compound leaflets and hanging racemes.","Krummes Astgerüst, Fiederblättchen und hängende Trauben."],["Bright racemes interrupt the black underside.","Helle Trauben unterbrechen die schwarze Unterkante."],["The spreading crown keeps three pale racemes.","Drei helle Trauben sitzen unter der ausladenden Krone."],["Forked trunk and three overlapping crown masses.","Gabelstamm und drei überlappende Kronenmassen."]],["An irregular, open crown balances on crooked limbs with strings of white flowers under the compound leaves.","Eine unregelmäßige offene Krone sitzt auf krummen Ästen mit weißen Blütentrauben unter dem gefiederten Laub."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    for bone,x,y,xx,yy,r,t in (("root-plate",0,0,.03,.52,.62,.34),("trunk",.03,.49,.30,5.08,.34,.23),("ld1",.29,4.96,.21,9.54,.23,.17),("ld2",.21,9.46,.40,13.74,.17,.12),("ld3",.39,13.69,.29,17.58,.12,.045)):
        k.loft(bone,bone,"black","y",[(x,y,0,r,r*.94),(xx,yy,0,t,t)],e=1.95,z=0,material="locust-bark")
        if s in ("50","100"):
            k.loft("bark-cut-"+bone,bone,"white","y",[(x-r*.37,y+.01,r*.15,r*.53,r*.60),(xx-t*.42,yy-.03,t*.21,t*.39,t*.57)],e=1.4,z=.2,material="locust-bark-young",role="texture")
    if s=="500":
        for tag,x,y,z,rx,rz,h in (("l1",-2.09,10.48,-.07,3.69,5.82,5.82),("l5",2.80,9.94,.76,4.11,5.22,5.94),("top",.23,15.77,-.13,4.25,4.16,4.08)):
            k.loft("crown-"+tag,"fol-"+tag,"black" if tag=="l1" else "white","y",[(x,y-3,z,rx*.26,rz*.36),(x,y,z,rx,rz),(x-.2,y+.46*h,z-.12,rx*.84,rz*.83),(x-.45,y+h,z-.21,rx*.18,rz*.13)],e=1.94,z=(z+rz,x+rx,y+h),material="locust-leaf-sun")
        return
    clumps=[("l1",-3.03,10.73,-.91,2.74,2.16,2.38),("l2",2.12,6.65,3.48,2.24,2.50,2.59),("l3",2.09,6.72,-3.48,2.21,2.41,2.45),("l4",-1.92,8.85,3.46,2.25,2.28,2.47),("l5",4.30,9.72,.90,2.60,2.11,2.36),("l6",-1.23,11.50,-3.52,2.08,2.29,2.24),("l7",-3.19,13.51,1.39,2.18,2.21,2.20),("l8",3.49,14.40,-1.32,2.21,1.99,2.17),("l9",.62,15.91,3.08,1.92,2.07,1.99),("l10",-1.61,17.00,-1.49,1.66,1.81,1.74),("l11",2.17,17.86,1.01,1.64,1.56,1.72),("top",.31,18.42,.02,1.78,1.65,1.42)]
    for tag,x,y,z,rx,rz,h in clumps:
        bone="fol-"+tag
        if tag!="top":
            a=tag+"-a";b=tag+"-b";k.cone("fork-"+tag,a,"black",k.frames[a]["o"],k.frames[b]["o"],.15,.095,z=0,material="locust-wood",role="body");k.cone("spur-"+tag,b,"black",k.frames[b]["o"],(x,y+.24,z),.095,.035,z=0,material="locust-wood",role="body")
        k.loft("shade-"+tag,bone,"black","y",[(x+.12,y-h*.70,z,.41*rx,.36*rz),(x,y,z,rx,rz),(x-.03,y+h*.41,z,.76*rx,.74*rz)],e=1.9,z=(z+rz,x+rx,y),material="locust-leaf-shade")
        k.loft("leaf-cloud-"+tag,bone,"white","y",[(x-.13,y-.30*h,z-.11,.63*rx,.58*rz),(x-.12,y+.23*h,z-.1,.88*rx,.88*rz),(x-.27,y+.64*h,z-.12,.64*rx,.68*rz),(x-.26,y+h,z-.03,.15*rx,.16*rz)],e=1.97,z=(z+rz+.02,x+rx+.02,y+h),material="locust-leaf-sun")
        if s!="200":
            for j,(u,v) in enumerate(((-.43,.30),(.36,.44),(.29,-.46)) if s=="50" else ((.37,.37),)):
                k.loft(f"leaflet-{tag}-{j}",bone,"tone-light" if j==1 else "white","y",[(x+rx*u,y+.18*h,z+rz*v,.30*rx,.28*rz),(x+rx*u,y+.44*h,z+rz*v,.44*rx,.40*rz),(x+rx*u-.09,y+.75*h,z+rz*v,.12*rx,.14*rz)],e=1.7,z=(z+rz+.03,x+rx+.03,y+h+.01),material="locust-leaf-sun")
    for tag in (("l2","l3","l4","l5","l6","l7","l8","l9") if s=="50" else ("l2","l3","l5","l7","l9") if s=="100" else ("l2","l5","l7")):
        bone="raceme-"+tag;x,y,z=k.frames[bone]["o"]
        k.loft("flowers-"+tag,bone,"white","y",[(x+.055,y-.41,z+.04,.04,.05),(x+.035,y-.22,z,.13,.13),(x,y-.07,z,.17,.15),(x,y+.1,z,.10,.10)],e=1.7,z=(z+.4,x+.4,y+.1),material="locust-flower")
def draw(a,s):
    figure(Kit("black-locust",a,None),s)
def model(m,s):
    figure(Kit("black-locust",None,m),s)
