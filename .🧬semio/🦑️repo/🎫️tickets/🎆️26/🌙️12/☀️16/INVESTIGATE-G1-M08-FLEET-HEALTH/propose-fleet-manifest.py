from pathlib import Path
import difflib,hashlib,json,os,tomllib

root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held"
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust/Cargo.toml")
base="b7d526371a1eef9785c24ca66df358248a60896918e91fec0e4ef69376feda0c";local="a9d348227ea81079c3b53b57fcbf5d1d1ebd2c909d823d45b35c96f25d9b9423";remote="ee87a5d663cde28e6f3a631c150478d7cae33a9fadd73b87607e5f4757418b02"
sha=lambda b:hashlib.sha256(b).hexdigest();data=[]
for digest in (base,local,remote):
 p=recovery/digest/"payload";assert p.is_file() and not p.is_symlink();raw=p.read_bytes();assert sha(raw)==digest;data.append(raw.decode())
assert not path.is_symlink() and sha(path.read_bytes())==local
original,ours,theirs=map(tomllib.loads,data);assert original["dependencies"]==theirs["dependencies"] and ours["dependencies"]!=original["dependencies"] and "description" not in ours["package"]
description=theirs["package"]["description"];assert description!=original["package"]["description"] and "\n" not in description and "\"" not in description
needle="\n[lib]\n";assert data[1].count(needle)==1;candidate=data[1].replace(needle,"\ndescription = \""+description+"\"\n"+needle,1);actual=tomllib.loads(candidate);ours["package"]["description"]=description;assert actual==ours
digest=sha(candidate.encode());folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not recovery.is_symlink() and not folder.is_symlink() and not target.is_symlink()
try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
except FileExistsError:assert sha(target.read_bytes())==digest
else:
 with os.fdopen(fd,"wb") as stream:stream.write(candidate.encode());stream.flush();os.fsync(stream.fileno())
out=ticket/"🗑️generated";out.mkdir(exist_ok=True);(out/"fleet-manifest.patch").write_text("".join(difflib.unified_diff(data[1].splitlines(True),candidate.splitlines(True),fromfile=str(path),tofile=str(path))))
(out/"fleet-manifest-candidate.json").write_text(json.dumps({"path":str(path),"base":base,"local":local,"remote":remote,"candidate":digest},indent=2)+"\n")
(ticket/"fleet-manifest-reconciliation.md").write_text("# Fleet Manifest Reconciliation\n\nThe formerly missing base was recovered and verified from g1-m06. The unapplied candidate retains the local dependency removals and takes the peer description. The peer dependency data equals the base despite textual reordering; the local and peer Rust source hashes agree. Python tomllib verifies that the candidate is the local TOML data with the peer description added. Full Cargo resolution and sealed verification are required.\n\nCandidate: `"+digest+"`.\n")
print("candidate",digest)
