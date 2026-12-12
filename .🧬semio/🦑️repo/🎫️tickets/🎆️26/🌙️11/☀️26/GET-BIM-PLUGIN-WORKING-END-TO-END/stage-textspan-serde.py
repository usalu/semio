from pathlib import Path
import difflib,hashlib
root=Path.cwd();ticket=Path(__file__).parent;base=Path('🧰️framework/🔨️modules/⚠️diagnostic');p=base/'📍️span/🦀️.rs';t=base/'🧪️tests/🛬️receiving/🦀️.rs'
a=(root/p).read_text();b=(root/t).read_text(); assert a.count('#[serde(rename_all = "camelCase")]')==1
na=a.replace('#[serde(rename_all = "camelCase")]','#[serde(rename_all = "camelCase", deny_unknown_fields)]')
needle=' assert_eq!(schema["$defs"]["TextSpan"]["required"],serde_json::json!(["line","column","length"]));'
assert b.count(needle)==1
nb=b.replace(needle,needle+'\n assert_eq!(schema["$defs"]["TextSpan"]["additionalProperties"],false);\n assert!(serde_json::from_value::<TextSpan>(serde_json::json!({"line":4,"column":7,"length":2,"extra":1})).is_err());')
patch=''.join(line for path,old,new in [(p,a,na),(t,b,nb)] for line in difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
(ticket/'textspan-serde-parity.patch').write_text(patch);print(hashlib.sha256(patch.encode()).hexdigest())
