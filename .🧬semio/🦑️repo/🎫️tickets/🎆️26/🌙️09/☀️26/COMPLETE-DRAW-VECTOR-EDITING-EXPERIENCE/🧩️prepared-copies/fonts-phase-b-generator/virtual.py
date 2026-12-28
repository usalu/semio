# Applies the checker's sources up to (not including) fonts-phase-b in memory and pickles the resulting files.
import runpy,sys,pickle,io,contextlib
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/check-all-plans.py"
sys.argv=[T]; g=runpy.run_path(T,run_name="loaded")
space=g["main"].__globals__
names=[row[0] for row in space["SOURCES"]]
space["SOURCES"]=space["SOURCES"][:names.index("fonts-phase-b")]
with contextlib.redirect_stdout(io.StringIO()):
    space["main"]()
pickle.dump({"overlay":dict(space["overlay"]),"new":dict(space["new_files"]),"moved":list(space["moved"]),"deleted":dict(space["deleted"]),"before":names[:names.index("fonts-phase-b")]},open(sys.argv[0] if False else "/private/tmp/claude-501/s/246139639898/scratchpad/pb/virtual.pkl","wb"))
print(len(space["overlay"]),"changed files")
