"""🔮️ Independent choice of the stranded images of the level cases with `pathlib` and `json` of the standard library."""
import json,pathlib,sys
table=json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf8"));depth=int(sys.argv[2])
def stranded(folders,image):
    parts=pathlib.PurePosixPath(image).parts[:-1]
    for level in range(min(depth,len(parts)),0,-1):
        row=folders.get("/".join(parts[:level]),{})
        if "owner" in row or "text" in row:
            try: pid=(row["owner"] if "owner" in row else json.loads(row["text"]))["pid"]
            except (ValueError,KeyError,TypeError): return False
            return pid not in table["alive"]
    return folders["/".join(parts)]["ageMilliseconds"]>table["graceMilliseconds"]
out=[]
for case in table["cases"]:
    rows=[case,*([case["beside"]] if "beside" in case else [])]
    out.append([row["image"] for row in rows if stranded(row["folders"],row["image"])])
print(json.dumps(out))
