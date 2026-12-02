"""🌱 Cut individual holographic plant components on their native joints."""
from repo_figure import figure
from bench_c import box

class Plant:
    def __init__(self,slug,wood,leaf,folder="🌳️vegetation"):
        self.fig=figure(folder+"/"+slug)
        self.fig.mats={s:wood if s in ("hull","hull-deep","hull-lift") else leaf for s in ("hull","hull-deep","hull-lift","visor","holo","cyan","glow","magenta")}
        self.fig.bone_mat={}
        self.sheets=[self.fig.at(n,dim=False) for n in (50,100,200,500)]

    def cut(self,design):
        tones=dict(D="hull-deep",H="hull",L="hull-lift",V="visor",O="holo",C="cyan",M="magenta")
        for line in design.strip().splitlines():
            label,*versions=line.split("|")
            kind,binding,name,finish=label.split()
            tone,_,material=finish.partition("@")
            for sheet,cell in zip(self.sheets,versions,strict=True):
                if cell.strip()=="-":continue
                bones=binding.split("/")
                bone=bones[-1] if sheet.scale==500 else bones[0]
                values=list(map(float,cell.split()))
                args=(bone,name,tones[tone])
                if kind=="turn":
                    lateral,*pairs=values
                    sheet.tube(*args,list(zip(pairs[::2],pairs[1::2])),ls=lateral,role="body",mat=material or None)
                elif kind=="rim":
                    from math import cos, sin, tau
                    z0,z1,outer,inner,count=values
                    for segment in range(int(count)):
                        a,b=tau*segment/count,tau*(segment+1)/count
                        points=[(r*cos(t),r*sin(t)) for r,t in ((outer,a),(outer,b),(inner,b),(inner,a))]
                        sheet.plate(bone,name+"-"+str(segment),tones[tone],points,z0,z1,role="body",mat=material or None)
                elif kind=="blade":
                    u0,root,middle,width,tip,end,thick=values
                    sheet.slab(*args,[(u0,-root),(middle,-width),(tip,-end),(tip,end),(middle,width),(u0,root)],-thick,thick,role="body",mat=material or None)
                elif kind=="facet":
                    start,end,*pairs=values
                    sheet.plate(*args,list(zip(pairs[::2],pairs[1::2])),start,end,role="body",mat=material or None)
                elif kind=="slab":
                    start,end,*pairs=values
                    sheet.slab(*args,list(zip(pairs[::2],pairs[1::2])),start,end,role="body",mat=material or None)
                elif kind=="beam":
                    u0,u1,w0,w1,r0,r1,depth=values
                    sheet.slab(*args,[(u0,w0-r0),(u1,w1-r1),(u1,w1+r1),(u0,w0+r0)],-depth,depth,role="body",mat=material or None)
                elif kind=="crystal":
                    x0,x1,y0,y1,z0,z1,corner,edge=values
                    frame=self.fig.frames[bone]
                    origin=frame["o"]
                    hx,hz=frame["w"][2],-frame["w"][0]
                    wx,wz=-hz,hx
                    cx,cz=(x0+x1)/2,(z0+z1)/2
                    halfx,halfz=(x1-x0)/2,(z1-z0)/2
                    hcenter=(cx-origin[0])*hx+(cz-origin[2])*hz
                    wcenter=(cx-origin[0])*wx+(cz-origin[2])*wz
                    depth=min(halfx/abs(wx) if abs(wx)>1e-5 else float("inf"),halfz/abs(wz) if abs(wz)>1e-5 else float("inf"))
                    bands=[(-depth,-depth+2*edge*depth),(-depth+2*edge*depth,depth-2*edge*depth),(depth-2*edge*depth,depth)]
                    for i,(lo,hi) in enumerate(bands):
                        h0,h1=-1e6,1e6
                        for h,w,r in ((hx,wx,halfx),(hz,wz,halfz)):
                            if abs(h)<1e-5:continue
                            for at in (lo,hi):
                                left,right=sorted(((-r-w*at)/h,(r-w*at)/h))
                                h0,h1=max(h0,left),min(h1,right)
                        inset=min(corner*.56,(h1-h0)*.14) if i!=1 else 0
                        lift=(y1-y0)*.12 if i!=1 else 0
                        c=min(corner*(.72 if i!=1 else 1),(h1-h0-2*inset)*.43,(y1-y0-2*lift)*.43)
                        profile=box(hcenter+h0+inset,y0+lift,hcenter+h1-inset,y1-lift,c)
                        points=[(h*(frame["u"][0]*hx+frame["u"][2]*hz)+(y-origin[1])*frame["u"][1],h*(frame["v"][0]*hx+frame["v"][2]*hz)+(y-origin[1])*frame["v"][1]) for h,y in profile]
                        sheet.plate(bone,name+("-rear","","-face")[i],tones[tone],points,wcenter+lo,wcenter+hi,role="body",mat=material or None)
                elif kind=="sail":
                    z0,z1,*pairs=values
                    origin=self.fig.frames[bone]["o"][2]
                    sheet.plate(*args,self.fig.sag(bone,list(zip(pairs[::2],pairs[1::2]))),z0-origin,z1-origin,role="body",mat=material or None)
                elif kind=="cross":
                    start,end,*pairs=values
                    sheet.bar(*args,list(zip(pairs[::2],pairs[1::2])),start,end,role="body",mat=material or None)
                else:raise ValueError(kind)

    def finish(self,notes,levels):
        for sheet,level in zip(self.sheets,levels,strict=True):
            sheet.decide(essence=notes[:2],proportions=notes[2:],simplified=level[:2],omitted=level[2:])
        self.fig.write(notes[:2])
