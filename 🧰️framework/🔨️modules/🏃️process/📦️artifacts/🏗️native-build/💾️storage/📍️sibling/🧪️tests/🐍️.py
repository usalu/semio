"""📍️ Independent oracle of the sibling placement of a funded child image: `<parent directory>-<hash>` next to the parent directory, anything else refused; written from the schema text with the standard library only."""
import json,posixpath,re,sys
HASH=re.compile(r"^[a-f0-9]{8,40}$")
def place(parent,hash_):
    if not HASH.fullmatch(hash_):return None
    head,tail=posixpath.split(parent.rstrip("/"))
    return posixpath.join(head,tail+"-"+hash_)
def resolve(parent,directory):
    head,tail=posixpath.split(parent.rstrip("/"))
    d_head,d_tail=posixpath.split(directory.rstrip("/"))
    if d_head!=head or not d_tail.startswith(tail+"-"):return None
    hash_=d_tail[len(tail)+1:]
    return hash_ if HASH.fullmatch(hash_) else None
def answers(path):
    d=json.load(open(path))
    return {
        "placement":[place(r["parent"],r["hash"]) for r in d["placement"]],
        "inverse":[resolve(r["parent"],r["directory"]) for r in d["placement"]],
        "refused":[resolve(r["parent"],r["directory"]) for r in d["refused"]],
        "badHash":[place(r["parent"],r["hash"]) for r in d["badHash"]],
    }
if __name__=="__main__":
    print(json.dumps(answers(sys.argv[2])))
