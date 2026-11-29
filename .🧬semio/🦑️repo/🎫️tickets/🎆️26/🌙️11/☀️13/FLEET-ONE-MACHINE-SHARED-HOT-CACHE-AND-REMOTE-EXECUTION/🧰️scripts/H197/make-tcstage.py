"""H197: the synthetic stage of the typecheck proof: the cumulative merged tree as `tree` (bases are not checked by the overlay builder)"""
import json,os,shutil
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H197"
d=SP+"/tcstage";shutil.rmtree(d,ignore_errors=True);os.makedirs(d)
shutil.copytree(SP+"/merged",d+"/tree")
json.dump({"version":1,"id":"tc","lane":"H197","title":"typecheck proof","bases":{},"deletes":[]},open(d+"/stage.json","w"))
