"""🔭️ The full search behind the list of what tests still read from tickets: every test file of the checkout, by the rule of `landTicketMentionsV1`. A script of the ticket, not part of the suite; it takes minutes. Usage: python3 -I full-ticket-read-search.py [checkout]"""
import json,os,re,sys
R=(sys.argv[1] if len(sys.argv)>1 else "/Users/ueli/Documents/semio").rstrip("/")+"/"
LIST="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🎫️ticket-reads/🔣️.json"
HEAD=".🧬semio/🦑️repo/🎫️tickets/"
held=R+LIST if os.path.exists(R+LIST) else "/Users/ueli/.local/share/semio/job-copy-has-its-own-semio-stage/tree/"+LIST
listed=[row["path"] for row in json.load(open(held,encoding="utf8"))["reads"]]
def mentions(text):
    out=set()
    for line in text.split("\n"):
        if line.lstrip().startswith(("*","/**","//","#")) or "@see" in line: continue
        for piece in line.split(HEAD)[1:]:
            path=(HEAD+re.split(r"""["'`$\\()*:\[\]{}<>|,;]""",piece)[0]).rstrip("/ .")
            parts=path[len(HEAD):].split("/")
            if len(parts)>=5 and ".." not in parts and "🗑️generated" not in parts: out.add(path)
    return sorted(out)
files=unlisted=0
for top in ["🧰️framework","✏️s","🌎️hub"]:
    for folder,folders,names in os.walk(R+top):
        folders[:]=[name for name in folders if name not in ("node_modules","target",".git","dist","🗑️generated")]
        for name in names:
            path=folder[len(R):]+"/"+name
            if not re.search(r"\.(ts|tsx|py|rs|mjs)$",name) or not ("/🧪️tests/" in path or ".test." in name): continue
            files+=1
            for found in mentions(open(R+path,encoding="utf8",errors="replace").read()):
                if os.path.exists(R+found) and not any(found==row or found.startswith(row+"/") for row in listed): unlisted+=1;print(path,"->",found,flush=True)
            if files%2000==0: print(f"{files} test files read, {unlisted} unlisted",file=sys.stderr,flush=True)
print(f"{files} test files read, {unlisted} unlisted")
