import json, itertools, sys
boxes = {
  "a": [[0,0,0],[2,2,2]], "b": [[1,1,0],[3,3,2]], "d": [[-1,1,0],[1,3,2]],
  "c": [[0.5,0.5,0.5],[2.5,2.5,1.5]], "h": [[-5,-5,1],[5,5,5]],
  "s": [[0,0,0],[2,2,1]], "t": [[1,0,1],[3,2,2]], "e": [[0.5,-1,0.25],[1.5,3,1.75]],
  "k": [[0,0,0],[4,4,1]], "g": [[1,1,1],[3,3,3]], "su": [[-14,-14,1],[14,14,15]], "sl": [[-14,-14,-13],[14,14,1]], "l": [[1,1,1],[3,3,2]]
}
cases = [
 ("fuse-then-intersect", ["a","b","c"], [("u","union","a","b"),("r","intersection","u","c")], "r"),
 ("fuse-then-subtract", ["a","b","c"], [("u","union","a","b"),("r","difference","u","c")], "r"),
 ("stacked-offset-fuse-then-subtract", ["s","t","e"], [("u","union","s","t"),("r","difference","u","e")], "r"),
 ("stacked-offset-fuse-then-intersect", ["s","t","e"], [("u","union","s","t"),("r","intersection","u","e")], "r"),
 ("three-way-chain-then-intersect", ["a","b","d","c"], [("u","union","a","b"),("v","union","u","d"),("r","intersection","v","c")], "r"),
 ("three-way-chain-then-subtract", ["a","b","d","c"], [("u","union","a","b"),("v","union","u","d"),("r","difference","v","c")], "r"),
 ("split-of-union-upper", ["a","b","h"], [("u","union","a","b"),("r","intersection","u","h")], "r"),
 ("split-of-union-lower", ["a","b","h"], [("u","union","a","b"),("r","difference","u","h")], "r"),
 ("interaction-split-upper-slab", ["a","g","su"], [("u","union","a","g"),("r","intersection","u","su")], "r"),
 ("interaction-split-lower-slab", ["a","g","sl"], [("u","union","a","g"),("r","intersection","u","sl")], "r"),
 ("fuse-then-fuse-coplanar-top", ["a","b","k"], [("u","union","a","b"),("r","union","u","k")], "r"),
 ("fuse-then-fuse-overlap-top", ["a","b","l"], [("u","union","a","b"),("r","union","u","l")], "r"),
]
def vol(names, steps, out):
    axes=[]
    for i in range(3):
        axes.append(sorted({boxes[n][k][i] for n in names for k in (0,1)}))
    total = 0.0
    for ix in range(len(axes[0])-1):
      for iy in range(len(axes[1])-1):
        for iz in range(len(axes[2])-1):
            lo=[axes[0][ix],axes[1][iy],axes[2][iz]]; hi=[axes[0][ix+1],axes[1][iy+1],axes[2][iz+1]]
            c=[(lo[i]+hi[i])/2 for i in range(3)]
            inside={n: all(boxes[n][0][i]<c[i]<boxes[n][1][i] for i in range(3)) for n in names}
            val=dict(inside)
            for (r,op,l,rr) in steps:
                val[r] = (val[l] or val[rr]) if op=="union" else (val[l] and val[rr]) if op=="intersection" else (val[l] and not val[rr])
            if val[out]:
                total += (hi[0]-lo[0])*(hi[1]-lo[1])*(hi[2]-lo[2])
    return total
out=[]
for name,names,steps,o in cases:
    out.append({"name":name,"boxes":{n:{"min":boxes[n][0],"max":boxes[n][1]} for n in names},
      "steps":[{"as":r,"operation":op,"left":l,"right":rr} for r,op,l,rr in steps],"result":o,"volume":vol(names,steps,o)})
path=sys.argv[1]
doc={"description":"Axis-box booleans whose later operand meets the earlier result's coplanar, slit-bearing faces. Volumes come from coordinate-compressed cell evaluation, independent of any kernel.","cases":out}
open(path,"w").write(json.dumps(doc,indent=2)+"\n")
for c in out: print(c["name"],c["volume"])
