import json,sys
w,d,limit=map(int,sys.argv[1:]); paths=[]
for i in range(w):
 for depth in range(d):
  if len(paths)>=limit: break
  paths.append([i]+[0]*depth)
print(json.dumps({"count":len(paths),"path":paths[-1]}))
