from pathlib import Path
import argparse, hashlib, json, os, tomllib

MAP={"semio_os_kernel::os_vcs::io::binary::entity_identity::control::":"semio_os_vcs_entity_identity::control::","semio_os_kernel::os_identity::":"semio_os_identity::","semio_os_kernel::CHANNEL_VERSION":"semio_os_channel::CHANNEL_VERSION","semio_os_kernel::admit_guest_channel_version":"semio_os_channel::admit_guest_channel_version"}
def rewrite_code(text):
 for old,new in MAP.items():text=text.replace(old,new)
 return text
def rewrite_manifest(text,leaves):
 marker="semio-os-kernel = { workspace = true }\n"
 if text.count(marker)!=1 or "[dev-dependencies]\n" not in text:raise ValueError("unexpected kernel/dev dependency shape")
 result=text.replace(marker,"".join(f"{name} = {{ path = \"{path}\" }}\n" for name,path in leaves),1)
 result=result.replace("[dev-dependencies]\n","[dev-dependencies]\n"+marker,1)
 parsed=tomllib.loads(result)
 assert "semio-os-kernel" not in parsed["dependencies"] and "semio-os-kernel" in parsed["dev-dependencies"]
 assert all(name in parsed["dependencies"] for name,_ in leaves)
 return result
def self_test():
 fixture=json.loads(Path(__file__).with_name("emitter-leaf-rewrite-cases.json").read_text())
 for row in fixture["cases"]:assert rewrite_code(row["source"])==row["expected"]
 text="[dependencies]\nsemio-os-kernel = { workspace = true }\n[dev-dependencies]\nserde_json = \"1\"\n"
 output=rewrite_manifest(text,[("semio-os-identity","../identity")]);value=tomllib.loads(output)
 assert value["dependencies"]["semio-os-identity"]["path"]=="../identity" and value["dev-dependencies"]["semio-os-kernel"]["workspace"]
 print("synthetic rewrite cases and TOML ownership passed")
def prepare(root,apply):
 base=root/"🧰️framework/🛍️products/💻️os/🔨️modules";interpreter=base/"🔌️plugin/🧠️interpreter"
 owners=[("🏃️runtime",["semio-os-vcs-entity-identity","semio-os-identity","semio-os-channel"]),("🚪️io/📞️imports",["semio-os-vcs-entity-identity","semio-os-identity"])]
 leaves={"semio-os-vcs-entity-identity":base/"🌿️vcs/🚪️io/💾️binary/🪪️entity-identity/📦️packages/🦀️rust","semio-os-identity":base/"🪪️identity/📦️packages/🦀️rust","semio-os-channel":base/"📡️spr/🧵️channel/📦️packages/🦀️rust"}
 changes={}
 for name,wanted in owners:
  owner=interpreter/name;manifest=owner/"📦️packages/🦀️rust/Cargo.toml";original=manifest.read_text();spec=[]
  for leaf in wanted:
   path=leaves[leaf];data=tomllib.loads((path/"Cargo.toml").read_text());assert data["package"]["name"]==leaf
   spec.append((leaf,Path(os.path.relpath(path,manifest.parent)).as_posix()))
  changes[manifest]=(original,rewrite_manifest(original,spec))
  for path in owner.rglob("*.rs"):
   if "🧪️tests" in str(path) or "🧮️unit" in str(path):continue
   original=path.read_text();updated=rewrite_code(original)
   if original!=updated:changes[path]=(original,updated)
  assert any(path!=manifest and owner in path.parents for path in changes), name
 assert len(changes)==9, f"expected seven source files and two manifests, saw {len(changes)}"
 for path,(original,updated) in changes.items():
  print(("WRITE " if apply else "PLAN ")+str(path.relative_to(root))+" "+hashlib.sha256(original.encode()).hexdigest()+" -> "+hashlib.sha256(updated.encode()).hexdigest())
 if apply:
  for path,(original,_) in changes.items():assert path.read_text()==original, str(path)
  for path,(_,updated) in changes.items():path.write_text(updated)
if __name__=="__main__":
 parser=argparse.ArgumentParser();parser.add_argument("--root",default=".");parser.add_argument("--apply",action="store_true");parser.add_argument("--self-test",action="store_true");args=parser.parse_args()
 if args.self_test:self_test()
 else:prepare(Path(args.root).resolve(),args.apply)
