"""🖋️ A fluted, buttressed bole rises through regular whorls of feathery branches to a narrow leader."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A fluted, buttressed bole rises through regular whorls of feathery branches to a narrow leader.","Ein gerippter Stamm mit Wurzelanläufen steigt durch regelmäßige Quirle federiger Äste zu einem schmalen Wipfel."])
DECISIONS=bilingual_decisions([["Individual feathered sprays and ribbed buttresses.","Einzelne fiederige Triebe und gerippte Wurzelanläufe."],["Tiered whorls and sharp black undersides.","Gestufte Quirle und scharfe schwarze Unterseiten."],["Overlapping whorls form a long tapered cone.","Überlappende Quirle bilden einen langen spitzen Kegel."],["A single stepped spire above the buttress.","Eine gestufte Spitze über dem Wurzelanlauf."]],["A fluted, buttressed bole rises through regular whorls of feathery branches to a narrow leader.","Ein gerippter Stamm mit Wurzelanläufen steigt durch regelmäßige Quirle federiger Äste zu einem schmalen Wipfel."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    line=[("root-plate",0,.55,.72,.44),("trunk-1",.49,7.05,.44,.33),("trunk-2",6.98,13.07,.33,.24),("trunk-3",12.97,19.05,.24,.17),("trunk-4",18.98,25.04,.17,.10),("leader",24.98,30,.10,.01)]
    for bone,y,t,r,q in line:
        k.loft(bone,bone,"black" if s=="500" else "white","y",[(0,y,0,r,r*.91),(0,t,0,q,q*.95)],e=2.1,z=0,material="metasequoia-bark")
        if s in ("50","100"):
            k.loft("flute-"+bone,bone,"black","y",[(r*.37,y,r*.47,r*.50,r*.47),(q*.39,t,q*.46,q*.51,q*.43)],e=1.48,z=.1,material="metasequoia-bark",role="texture")
    if s=="500":
        for tag,x,y,z,rx,rz,h in ((1,.23,3.15,-.02,4.40,4.40,7.50),(3,.13,8.52,-.05,3.89,3.83,6.12),(5,.02,14.18,0,3.11,3.05,6.14),(7,.02,19.71,0,2.38,2.27,5.55),(9,0,24.34,.01,1.51,1.43,5.66)):
            k.loft("spire"+str(tag),f"branch-{tag}-1","black" if tag in (1,5) else "white","y",[(x,y-.45,z,rx*.83,rz*.85),(x,y,z,rx,rz),(x,y+h*.51,z,rx*.55,rz*.56),(x,y+h,z,.037,.041)],e=2,z=(z+rz,x+rx,y+h),material="metasequoia-foliage-sun")
        return
    whorls=[(1,2.21,4.62,4.16,4.38,4.42,2.76),(2,4.76,4.16,4.05,4.12,4.09,2.79),(3,7.34,3.94,3.89,3.86,3.97,2.75),(4,9.82,3.66,3.54,3.58,3.55,2.67),(5,12.42,3.32,3.22,3.27,3.30,2.64),(6,14.93,2.98,2.92,2.90,2.94,2.56),(7,17.52,2.60,2.53,2.53,2.57,2.45),(8,20.07,2.21,2.13,2.07,2.17,2.39),(9,22.58,1.71,1.65,1.63,1.69,2.24),(10,25.13,1.18,1.12,1.13,1.19,2.18)]
    for i,y,e,w,n,so,h in whorls:
        for j,(x,z) in enumerate(((e,0),(.05,n),(-w,.03),(-.07,-so)),1):
            bone=f"branch-{i}-{j}";rx=max(abs(x)*.49,abs(z)*.29);rz=max(abs(z)*.49,abs(x)*.29);cx=x*.51;cz=z*.51
            k.loft("shade-"+bone,bone,"black","y",[(cx*.81,y+.32*h,cz*.81,rx*.53,rz*.55),(cx,y+.48*h,cz,rx,rz),(cx*.83,y+.87*h,cz*.83,rx*.70,rz*.70)],e=1.7,z=(cz+rz,cx+rx,y+h),material="metasequoia-foliage-shade")
            k.loft("spray-"+bone,bone,"white","y",[(cx*.97,y+.50*h,cz*.97,rx*.84,rz*.84),(cx*.86,y+.64*h,cz*.86,rx*.87,rz*.86),(cx*.52,y+h,cz*.52,rx*.21,rz*.24)],e=1.48,z=(cz+rz+.02,cx+rx+.02,y+h+.02),material="metasequoia-foliage-sun")
            if s=="50":
                for jx,zz in enumerate((-.38,.40)):
                    k.loft(f"feather-{bone}-{jx}",bone,"tone-light" if jx else "white","y",[(cx,y+.54*h,cz+rz*zz,.46*rx,.36*rz),(cx*.94,y+.69*h,cz+rz*zz,.51*rx,.40*rz),(cx*.70,y+.90*h,cz+rz*zz,.09*rx,.07*rz)],e=1.45,z=(cz+rz+.04,cx+rx+.04,y+h+.04),material="metasequoia-foliage-sun")
    profile(k,"summit","top-spray","W","y","metasequoia-foliage-sun","0,26300,0,1110,1090 0,27400,0,920,890 0,28400,0,530,515 0,30000,0,12,12",exp=1.72)
def draw(a,s):
    figure(Kit("dawn-redwood",a,None),s)
def model(m,s):
    figure(Kit("dawn-redwood",None,m),s)
