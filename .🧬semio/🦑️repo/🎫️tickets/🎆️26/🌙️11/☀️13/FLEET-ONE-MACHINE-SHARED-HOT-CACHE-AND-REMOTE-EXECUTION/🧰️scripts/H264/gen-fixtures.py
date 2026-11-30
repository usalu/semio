import json,plistlib,sys
real,fixture,oracle=sys.argv[1:4]
f=json.load(open(fixture,encoding="utf-8"))
decisions=f["decisions"]
def row(name,mounted,handles,creator,age,action,reason,inside=True,declared=False):
    return {"name":name,"facts":{"inside":inside,"declared":declared,"mounted":mounted,"handles":handles,"creator":creator,"ageMs":age},"expect":{"action":action,"reason":reason}}
by={r["name"]:r for r in decisions}
by["an attached image stays"]=row("an attached image of a gone creator that nothing else holds is detached and removed",True,0,"gone",25200000,"remove","attached-creator-gone")
by["mounted beats open handle"]=row("an attached image that another process holds stays",True,3,"none",25200000,"keep","open-handle")
del by["an attached image stays"],by["mounted beats open handle"]
decisions=[r for r in decisions if r["name"] not in("an attached image stays","mounted beats open handle")]
decisions+= [
 row("an attached image of a gone creator that nothing else holds is detached and removed",True,0,"gone",25200000,"remove","attached-creator-gone"),
 row("an attached foreign image at six hours is detached and removed",True,0,"none",21600000,"remove","attached-foreign-aged"),
 row("an attached foreign image one millisecond below six hours stays",True,0,"none",21599999,"keep","young"),
 row("an attached image whose creator lives stays",True,0,"alive",25200000,"keep","creator-alive"),
 row("an attached image that another process holds stays",True,3,"none",25200000,"keep","open-handle"),
 row("an attached image with unreadable holders stays",True,None,"gone",25200000,"keep","handles-unknown"),
]
f["decisions"]=decisions
r=plistlib.load(open(real,"rb"))
def clean(image):
    image=dict(image)
    image["image-path"]=image["image-path"].replace("/Users/ueli/Documents/semio","/w").replace("/Users/ueli/.sinc/play","/p")
    for e in image["system-entities"]:
        if "mount-point" in e:e["mount-point"]=e["mount-point"].replace("/Users/ueli/Documents/semio","/w").replace("/Users/ueli/.sinc/play","/p")
    return image
real_images=[clean(i) for i in r["images"][:3]]
synthetic=[
 {"image-path":"/tmp/h197-udrw-32-krZddG & co/i.dmg","image-type":"read/write disk image","system-entities":[{"content-hint":"GUID_partition_scheme","dev-entry":"/dev/disk40"},{"content-hint":"x","dev-entry":"/dev/disk40s1","mount-point":"/tmp/h197-udrw-32-krZddG & co/m"},{"content-hint":"y","dev-entry":"/dev/disk41"}]},
 {"image-path":"/tmp/nodisk.sparseimage","image-type":"sparse disk image","system-entities":[{"content-hint":"z"}]},
 {"image-path":"/tmp/slices-only.dmg","image-type":"x","system-entities":[{"dev-entry":"/dev/disk50s2"},{"dev-entry":"/dev/disk50"}]},
]
def plist(images):return plistlib.dumps({"framework":"710","images":images},fmt=plistlib.FMT_XML).decode("utf-8")
f["plists"]=[{"name":"three attached images as the machine prints them","text":plist(real_images)},{"name":"escaped path, no whole disk, slices before the whole disk","text":plist(synthetic)},{"name":"no image attached","text":plist([])}]
f["losetups"]=[{"name":"two loop devices on one file, a path with spaces and a deleted file","text":"/dev/loop0 /srv/a.img\n/dev/loop1 /srv/a.img\n/dev/loop2 /srv/with space/b.img\n/dev/loop3 /srv/gone.img (deleted)\n\n"},{"name":"nothing attached","text":""}]
f["lsofs"]=[
 {"name":"the helper of an attached image is not a holder","self":10,"text":"p100\ncdiskimages-helper\np200\ncbun\n"},
 {"name":"this process is not a holder","self":200,"text":"p200\ncbun\n"},
 {"name":"two other processes","self":1,"text":"p5\ncvim\np6\ncbun\np7\ncdiskimages-help\n"},
 {"name":"nothing","self":1,"text":""}]
json.dump(f,open(fixture,"w",encoding="utf-8"),ensure_ascii=False,indent=1);open(fixture,"a").write("\n")
src=open(oracle,encoding="utf-8").read()
src=src.replace('    if f["mounted"] is None: return ("keep", "attach-unknown")\n    if f["mounted"]: return ("keep", "mounted")\n','    if f["mounted"] is None: return ("keep", "attach-unknown")\n')
src=src.replace('    return ("remove", "creator-gone" if f["creator"] == "gone" else "foreign-aged")','    return ("remove", ("attached-" if f["mounted"] else "") + ("creator-gone" if f["creator"] == "gone" else "foreign-aged"))')
src=src.replace("import json, sys\n","import json, plistlib, re, sys\n",1)
src=src.replace('print(json.dumps({','''def plist(text):
    found = {}
    for image in plistlib.loads(text.encode("utf-8")).get("images", []):
        wholes = [e["dev-entry"] for e in image.get("system-entities", []) if re.fullmatch(r"/dev/disk\\d+", e.get("dev-entry", ""))]
        found.setdefault(image["image-path"], [])
        for device in wholes[:1]:
            if device not in found[image["image-path"]]: found[image["image-path"]].append(device)
    return found


def losetup(text):
    found = {}
    for line in text.splitlines():
        line = line.strip()
        if not line: continue
        device, _, rest = line.partition(" ")
        path = rest.strip()
        if path.endswith(" (deleted)"): path = path[: -len(" (deleted)")]
        found.setdefault(path, []).append(device)
    return found


def lsof(case):
    count, pid = 0, None
    for line in case["text"].splitlines():
        if line[:1] == "p": pid = int(line[1:])
        elif line[:1] == "c" and pid != case["self"] and not line[1:].startswith("diskimages"): count += 1
    return count


print(json.dumps({''',1)
src=src.replace('    "transitions": [legal(c) for c in work.get("transitions", [])],\n','    "transitions": [legal(c) for c in work.get("transitions", [])],\n    "plists": [plist(t) for t in work.get("plists", [])],\n    "losetups": [losetup(t) for t in work.get("losetups", [])],\n    "lsofs": [lsof(c) for c in work.get("lsofs", [])],\n')
open(oracle,"w",encoding="utf-8").write(src)
