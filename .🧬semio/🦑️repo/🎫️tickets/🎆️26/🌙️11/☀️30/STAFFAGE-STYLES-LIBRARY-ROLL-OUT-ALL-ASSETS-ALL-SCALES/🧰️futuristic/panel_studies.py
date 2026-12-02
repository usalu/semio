"""📐 Literal plate, shell and section schedules for individual staffage studies."""
from bench_c import box,octa
from repo_figure import figure

class Study:
    def __init__(self,slug,material):
        self.fig=figure("👤️humans/"+slug)
        self.fig.mats={s:material for s in ("hull","hull-deep","hull-lift","cyan","glow","holo","visor","magenta")}
        self.fig.bone_mat={}
    def sheet(self,scale,schedule):
        self.d=self.fig.at(scale,dim=scale!=500)
        for row in schedule.strip().splitlines():
            if not row.strip():continue
            kind,bone,name,swatch,*coords=row.split()
            nums=[float(x) for x in coords]
            for side in ("-l","-r") if "*" in bone else ("",):
                b=bone.replace("*",side)
                id=name.replace("*",side)
                if kind=="box":
                    u,v,x,y,c,half=nums
                    self.d.plate(b,id,swatch,box(u,v,x,y,c),-half,half,role="body")
                elif kind=="side" or kind=="floor":
                    lo,hi,*xy=nums
                    pts=list(zip(xy[::2],xy[1::2]))
                    self.d.plate(b,id,swatch,self.fig.sag(b,pts) if kind=="floor" else pts,lo,hi,role="body")
                elif kind=="tube":
                    flat,*ur=nums
                    self.d.tube(b,id,swatch,list(zip(ur[::2],ur[1::2])),ls=flat,role="body")
                elif kind=="bar":
                    start,end,rv,rw=nums
                    self.d.bar(b,id,swatch,octa(0,0,rv,rw),start,end,role="body")
                elif kind=="cap":
                    start,end,*xy=nums
                    self.d.bar(b,id,swatch,list(zip(xy[::2],xy[1::2])),start,end,role="body")
                elif kind=="top":
                    start,end,*xy=nums
                    self.d.slab(b,id,swatch,list(zip(xy[::2],xy[1::2])),start,end,role="body")
                elif kind=="ring":
                    x,y,outer,inner,lo,hi=nums
                    self.d.ring(b,id,swatch,(x,y),outer,inner,lo,hi,role="body")
                else:
                    raise ValueError(kind)
        return self.d
    def panels(self,parts):
        rows=[[] for _ in range(4)]
        for definition in parts.strip().splitlines():
            if not definition.strip():continue
            label,*versions=definition.split("|")
            if len(versions)!=4:raise ValueError(label)
            for column,coords in zip(rows,versions,strict=True):
                if coords.strip()!="-":column.append(label.strip()+" "+coords.strip())
        for n,column in zip((50,100,200,500),rows,strict=True):
            self.sheet(n,"\n".join(column))
    def write(self,notes,proportions,levels):
        for d,(en,de,omit,omitted) in zip(self.fig.sheets.values(),levels,strict=True):
            d.decide(essence=notes,proportions=proportions,simplified=(en,de),omitted=(omit,omitted))
        self.fig.write(notes)
