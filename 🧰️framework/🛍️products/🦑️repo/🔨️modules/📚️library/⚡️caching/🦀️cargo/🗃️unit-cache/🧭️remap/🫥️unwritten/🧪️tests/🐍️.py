"""🐍️ Independent oracle: reads the compiled macro library of two lanes and says whether they are the same file and which of them hold the path of their lane. usage: 🐍️.py <lane root> <lane root>"""
import hashlib,json,os,sys
def library(lane):
    found=[os.path.join(folder,name) for folder,_,names in os.walk(os.path.join(lane,"t")) for name in names if name.startswith("libpathmacro") and name.endswith((".dylib",".so"))]
    bodies=set()
    for path in found:
        with open(path,"rb") as file:bodies.add(file.read())
    assert len(bodies)==1,found
    return bodies.pop()
lanes=sys.argv[1:3];bodies=[library(lane) for lane in lanes]
print(json.dumps({"same":len({hashlib.sha256(body).hexdigest() for body in bodies})==1,"holds":[os.path.realpath(lane).encode() in body or lane.encode() in body for lane,body in zip(lanes,bodies)]}))
