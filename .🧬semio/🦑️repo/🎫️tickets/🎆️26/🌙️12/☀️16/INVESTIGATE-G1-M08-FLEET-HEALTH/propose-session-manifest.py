from pathlib import Path
import difflib,hashlib,json,os,tomllib

root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held"
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🪪️session/📦️packages/🦀️rust/Cargo.toml")
base="0a56408187a1cc60f54dfbc162b5336d1b1ad1c304e31e8d89e741b1666a8862";local="3a7be1baa1f1eba3f9a15b87eb1939fac995534e43e914a63d20a4230ffd110a";remote="917c6404915c6967efeedbe634b3a5ffb99ebe121b9bdbf7a0f34a300ca9bd9a"
sha=lambda b:hashlib.sha256(b).hexdigest();data=[]
for digest in (base,local,remote):
 p=recovery/digest/"payload";assert p.is_file() and not p.is_symlink();raw=p.read_bytes();assert sha(raw)==digest;data.append(raw.decode())
assert not path.is_symlink() and sha(path.read_bytes())==local
original,ours,theirs=map(tomllib.loads,data);assert original["package"]["metadata"]["semio"]["role"]=="library" and ours["package"]["metadata"]["semio"]["role"]=="tool" and "metadata" not in theirs["package"]
assert ours["dependencies"]==original["dependencies"] and ours["package"]["version"]==original["package"]["version"] and ours["package"]["edition"]==original["package"]["edition"]
needle="\n[lints]\n";assert data[2].count(needle)==1;candidate=data[2].replace(needle,"\n[package.metadata.semio]\nrole = \"tool\"\n"+needle,1);actual=tomllib.loads(candidate);theirs["package"]["metadata"]={"semio":{"role":"tool"}};assert actual==theirs
digest=sha(candidate.encode());folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not recovery.is_symlink() and not folder.is_symlink() and not target.is_symlink()
try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
except FileExistsError:assert sha(target.read_bytes())==digest
else:
 with os.fdopen(fd,"wb") as stream:stream.write(candidate.encode());stream.flush();os.fsync(stream.fileno())
out=ticket/"🗑️generated";out.mkdir(exist_ok=True);(out/"session-manifest.patch").write_text("".join(difflib.unified_diff(data[1].splitlines(True),candidate.splitlines(True),fromfile=str(path),tofile=str(path))))
(out/"session-manifest-candidate.json").write_text(json.dumps({"path":str(path),"base":base,"local":local,"remote":remote,"candidate":digest},indent=2)+"\n")
(ticket/"session-manifest-reconciliation.md").write_text("# Session Manifest Reconciliation\n\nThe formerly missing base was recovered and verified from g1-m06. The unapplied candidate retains the local `tool` classification and the peer workspace metadata, dependency set and more specific description. Python tomllib verifies that the candidate is exactly the peer TOML data with the local classification restored. Peer and local bytes remain preserved by content hash. Current peer head, independent parser tests, Cargo resolution and sealed verification are required before application.\n\nCandidate: `"+digest+"`.\n")
print("candidate",digest)
