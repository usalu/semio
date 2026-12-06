"""📊 Independently count the physical Semio action and content trees."""
from pathlib import Path
import json,os,sys
root=Path(sys.argv[1]);count=0;size=0
for name in ("ac","cas"):
 base=root/name
 for directory,folders,files in os.walk(base,followlinks=False):
  for file in files:
   size+=os.stat(Path(directory)/file).st_size
   if name=="ac":count+=1
print(json.dumps({"entries":count,"bytes":size}))
