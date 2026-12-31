#!/usr/bin/env python3
"""🏷️ Which files of a checkout an import by the name of one of our own packages leads to (`@semio-tech/process/x`), by the `exports` of its package.json, looked for in the `node_modules` of the root, then in those of the folders right below it that hold own packages: every condition of the entry, or the path itself in a package without `exports`. Import: `Names(root, source)`, where `source(rel)` gives the file whose text counts (a stage's before live's). Test: python3 -I by_name.py --test"""
import json,os,re,sys,tempfile
NAME=re.compile(r'["\'](@semio[\w-]*/[^"\'\n]+)["\']')
def leaves(value):
    if isinstance(value,str):return [value]
    return [x for v in (value.values() if isinstance(value,dict) else value if isinstance(value,list) else []) for x in leaves(v)]
class Names:
    def __init__(self,root,source=None):self.root=os.path.realpath(root);self.source=source or (lambda rel:self.root+"/"+rel);self.known={};self.holders=[""]+[n+"/" for n in sorted(os.listdir(self.root)) if n!="node_modules" and os.path.isdir(f"{self.root}/{n}/node_modules") and any(s.startswith("@semio") for s in os.listdir(f"{self.root}/{n}/node_modules"))]
    def package(self,name):
        if name not in self.known:
            folder=os.path.realpath(next((p for p in(f"{self.root}/{h}node_modules/{name}" for h in self.holders) if os.path.isdir(p)),self.root+"/node_modules/"+name));inside=folder.startswith(self.root+"/") and "/node_modules/" not in folder[len(self.root):]
            rel=os.path.relpath(folder,self.root) if inside else None;text={}
            if rel:
                try:text=json.load(open(self.source(rel+"/package.json"),encoding="utf8"))
                except (OSError,ValueError):pass
            self.known[name]=(rel,text.get("exports"))
        return self.known[name]
    def files(self,spec):
        parts=spec.split("/");rel,exports=self.package("/".join(parts[:2]));rest="/".join(parts[2:])
        if rel is None:return []
        if exports is None:aims=["./"+rest] if rest else []
        elif isinstance(exports,dict) and any(k.startswith(".") for k in exports):aims=leaves(exports.get("./"+rest if rest else ".",[]))
        else:aims=leaves(exports) if not rest else []
        return [rel+"/package.json"]+[os.path.normpath(rel+"/"+a) for a in aims if a.startswith("./")]
    def named(self,text):return sorted({f for spec in NAME.findall(text) for f in self.files(spec)})
def test():
    with tempfile.TemporaryDirectory() as d:
        d=os.path.realpath(d);os.makedirs(d+"/m/p");os.makedirs(d+"/m/q");os.makedirs(d+"/node_modules/@semio-tech");os.makedirs(d+"/node_modules/@semio-tech/far")
        for n in "pq":os.symlink(d+"/m/"+n,d+"/node_modules/@semio-tech/"+n)
        json.dump({"exports":{".":"./a.ts","./x":{"types":"./x.d.ts","default":"./x.js"}}},open(d+"/m/p/package.json","w"));json.dump({},open(d+"/m/q/package.json","w"));n=Names(d)
        assert n.named('import "@semio-tech/p";')==["m/p/a.ts","m/p/package.json"]
        assert n.named("import('@semio-tech/p/x')")==["m/p/package.json","m/p/x.d.ts","m/p/x.js"]
        assert n.named('"@semio-tech/q/deep/f.ts"')==["m/q/deep/f.ts","m/q/package.json"];assert n.named('"@semio-tech/p/none"')==["m/p/package.json"];assert n.named('"@semio-tech/far/x" "react"')==[]
        os.makedirs(d+"/m/r");os.makedirs(d+"/hub/node_modules/@semio-tech");os.symlink(d+"/m/r",d+"/hub/node_modules/@semio-tech/r");json.dump({"exports":"./r.ts"},open(d+"/m/r/package.json","w"));assert Names(d).named('import "@semio-tech/r"')==["m/r/package.json","m/r/r.ts"]
    print("passes")
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else sys.exit(__doc__)
