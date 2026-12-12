from pathlib import Path
from difflib import unified_diff
import hashlib
import json

base='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/'
cases=[]
path=base+'🦀️.rs'
old='''        let exact = matches!(selection, ["test", "-p", _, "--lib", "--message-format=json-render-diagnostics"]
            | ["test", "-p", _, "--test", _, "--message-format=json-render-diagnostics"]);'''
new='''        let word = |s: &str| !s.is_empty() && !s.starts_with('-');
        let manifest = |s: &str| !s.starts_with('-') && !s.contains(['\\\\', ':'])
            && s.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
            && s.rsplit('/').next() == Some("Cargo.toml");
        let exact = match selection {
            ["test", "-p", _, "--lib", "--message-format=json-render-diagnostics"]
            | ["test", "-p", _, "--test", _, "--message-format=json-render-diagnostics"] => true,
            ["test", "--manifest-path", file, "-p", package, "--lib", "--message-format=json-render-diagnostics"] => manifest(file) && word(package),
            ["test", "--manifest-path", file, "-p", package, "--test", target, "--message-format=json-render-diagnostics"] => manifest(file) && word(package) && word(target),
            _ => false,
        };'''
cases.append((path,'001b40ac288872eee064f6b1fbe958f6e65e56e3b1fbac2e2313fb6243ee83ec',old,new))
path=base+'🧪️tests.rs'
old='\n#[test]\nfn cargo_worker_stops_at_idle_and_running_windows()'
new='''
#[test]
fn cargo_manifest_selections_match_shared_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("../../🧪️tests/cargo-request-vectors.json")).unwrap();
    for row in vectors.as_array().unwrap() {
        if row["name"] == "missing manifest" { continue; }
        let mut arguments = crate::direct_test_file::cargo_test_ingress_arguments().map(str::to_owned).collect::<Vec<_>>();
        arguments.extend(row["selection"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()));
        let wire = json!({"version":1,"arguments":arguments,"preparationMs":100,"executionMs":50});
        assert_eq!(Request::open(&wire.to_string()).is_some(), row["valid"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn cargo_worker_stops_at_idle_and_running_windows()'''
cases.append((path,'1e8df5ea2b09f9a06bf8fb39917d655f8bce92dbb2fed38c6dfdd680f90fb8ba',old,new))
path=base+'🔣️.json'
word={'type':'string','minLength':1,'pattern':'^[^-]'}
manifest={'type':'string','pattern':r'^(?!-)(?!/)(?!.*[\\:])(?!.*//)(?!.*(?:^|/)\.{1,2}/)(?:[^/]+/)*Cargo\.toml$'}
items=[{'const':'test'},{'const':'--manifest-path'},manifest,{'const':'-p'},word]
variants=[]
for suffix in [[{'const':'--lib'}],[{'const':'--test'},word]]:
 seq=items+suffix+[{'const':'--message-format=json-render-diagnostics'}]
 variants.append({'type':'array','items':seq,'additionalItems':False,'minItems':len(seq),'maxItems':len(seq)})
definition=json.dumps({'oneOf':variants},ensure_ascii=False,indent=2).replace('\n','\n    ')
old='  "definitions": {\n'
new=old+'    "ManifestSelection": '+definition+',\n'
cases.append((path,'707e13f17ba5dd55f6078227cfc965c8da9f1097ca61abdb852abcab83c6f5fb',old,new))
parts=[]
for path,digest,old,new in cases:
 data=Path(path).read_bytes();assert hashlib.sha256(data).hexdigest()==digest
 original=data.decode();assert original.count(old)==1
 updated=original.replace(old,new,1)
 parts.extend(unified_diff(original.splitlines(keepends=True),updated.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
Path(__file__).with_name('stdio-current-worker-staged.patch').write_text(''.join(parts))
Path(__file__).with_name('stdio-manifest-selection.schema.json').write_text(json.dumps({'$schema':'http://json-schema.org/draft-07/schema#','oneOf':variants},ensure_ascii=False,indent=2)+'\n')
print('staged scoped worker, schema and existing neutral corpus test')
