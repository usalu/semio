"""📐 Author bone-local plate schedules in millimetres."""
from panel_studies import Study

class Model(Study):
    def draw(self, schedule, materials):
        self.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),self.fig.mats["hull"]) for b in self.fig.asset["rig"]["bones"]}
        swatches={"H":"hull","D":"hull-deep","L":"hull-lift","C":"cyan","M":"magenta","V":"visor","G":"glow"}
        converted=[]
        for row in schedule.strip().splitlines():
            label,*versions=row.split("|")
            kind,bone,name,swatch=label.split()
            cells=[]
            for spec in versions:
                if spec.strip()=="-":
                    cells.append("-")
                    continue
                values=[float(value)/1000 for value in spec.split()]
                if kind=="tube": values[0]*=1000
                cells.append(" ".join(str(round(value,6)) for value in values))
            converted.append("|".join([" ".join([kind,bone,name,swatches[swatch]]),*cells]))
        self.panels("\n".join(converted))
