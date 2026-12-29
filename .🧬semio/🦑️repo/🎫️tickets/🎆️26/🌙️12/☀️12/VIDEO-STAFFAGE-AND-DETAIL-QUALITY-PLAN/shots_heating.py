import importlib,sys,tempfile
from manim import tempconfig
from manim.renderer.cairo_renderer import CairoRenderer
_paint=CairoRenderer.update_frame
CairoRenderer.update_frame=lambda self,*a,**k: None
CairoRenderer.save_static_frame_data=lambda self,scene,mobs: setattr(self,"static_image",None)
B="🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip."
out=sys.argv[1]; step=float(sys.argv[2]); only=sys.argv[3:]
for short,clip in (("fundamentals","🧲️fundamentals"),("conduction","🧱️conduction")):
    M=importlib.import_module(B+clip+".🐍️")
    for name,cls in sorted(vars(M).items()):
        if not(name.startswith("Beat") and isinstance(cls,type)): continue
        key=short+"-"+name[4]
        if only and key not in only: continue
        class S(cls):
            nxt=step
            def play(self,*a,**k):
                super().play(*a,**k)
                t=self.renderer.time
                if t>=self.nxt:
                    _paint(self.renderer,self,ignore_skipping=True)
                    self.camera.get_image().convert("RGB").save(f"{out}/{key}_{t:05.1f}.png")
                    while self.nxt<=t: self.nxt+=step
        S.__name__=name; S.__module__=cls.__module__
        with tempfile.TemporaryDirectory() as d, tempconfig({"dry_run":True,"quality":"medium_quality","media_dir":d,"disable_caching":True,"verbosity":"ERROR","progress_bar":"none","save_last_frame":True}):
            try: S().render()
            except Exception as e: print("ERR",key,repr(e)[:200],flush=True)
        print(key,flush=True)
