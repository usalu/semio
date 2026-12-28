"""🔮️ Independent verdict of the home-root cases with `pathlib` of the standard library."""
import json,os,pathlib,sys
root=pathlib.Path(sys.argv[1]).resolve();data=json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf8"))
home=(root/data["account"]/".l").resolve();own=[(root/data[name]).resolve() for name in ("checkout","temporary")]
def within(folder,path): return path==folder or folder in path.parents
def reaches(word):
    path=root/word;path=path.parent.resolve()/path.name
    return (within(home,path) or within(path,home)) and not any(within(folder,path) and not within(folder,home) for folder in own)
print(json.dumps([any(reaches(word) for word in case["arguments"] if isinstance(word,str)) for case in data["cases"]]))
