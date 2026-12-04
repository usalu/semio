import json,sys
out=sys.argv[1]
R=lambda path,**kw:{"status":"resolved","path":path}
U=lambda reason:{"status":"unresolved","reason":reason}
B={"status":"builtin"};X={"status":"external"};K={"status":"unchecked"}
tree={
 "/v/tsconfig.json":'{\n // comment\n "compilerOptions":{"baseUrl":".","paths":{"@app/*":["src/*"],"@lib":["src/dir/index.ts"],"@none/*":["nowhere/*"],},},\n}',
 "/v/tsconfig.base.json":'{"compilerOptions":{"baseUrl":"./","paths":{"@base/*":["src/*"]}}}',
 "/v/nested/tsconfig.json":'{"extends":"../tsconfig.base.json","compilerOptions":{"baseUrl":".","paths":{"~/*":["lib/*"]}}}',"/v/nested2/tsconfig.json":'{"extends":"../tsconfig.base.json"}',"/v/nested2/y.ts":"",
 "/v/nested/lib/x.ts":"","/v/nested/y.ts":"",
 "/v/src/a.ts":"","/v/src/b.ts":"","/v/src/c.tsx":"","/v/src/d.d.ts":"","/v/src/e.js":"","/v/src/data.json":"{}",
 "/v/src/🧪️tests/🟦️.ts":"","/v/src/dir/index.ts":"","/v/src/mjs.mts":"","/v/src/cjs.cts":"","/v/src/asset.css":"",
 "/v/src/pkgdir/package.json":'{"main":"./lib/main.js"}',"/v/src/pkgdir/lib/main.ts":"",
 "/v/src/Case.ts":"",
 "/v/node_modules/plain/package.json":'{"name":"plain","main":"index.js"}',"/v/node_modules/plain/index.js":"","/v/node_modules/plain/index.d.ts":"",
 "/v/node_modules/plain/sub/thing.js":"","/v/node_modules/plain/sub/thing.d.ts":"",
 "/v/node_modules/@scoped/pkg/package.json":json.dumps({"name":"@scoped/pkg","exports":{".":{"types":"./t/main.d.ts","import":"./m/main.mjs","default":"./m/main.js"},"./feature":"./f/feature.d.ts","./utils/*":"./u/*.d.ts","./hidden":None,"./only-import":{"import":"./m/imp.d.mts"}}}),
 "/v/node_modules/@scoped/pkg/t/main.d.ts":"","/v/node_modules/@scoped/pkg/m/main.mjs":"","/v/node_modules/@scoped/pkg/m/main.js":"",
 "/v/node_modules/@scoped/pkg/f/feature.d.ts":"","/v/node_modules/@scoped/pkg/u/a.d.ts":"","/v/node_modules/@scoped/pkg/m/imp.d.mts":"",
 "/v/node_modules/typed/package.json":'{"types":"./types/index.d.ts"}',"/v/node_modules/typed/types/index.d.ts":"",
 "/v/node_modules/@types/onlytypes/index.d.ts":"",
 "/v/node_modules/noentry/package.json":'{"main":"./gone.js"}',
 "/v/pkgimp/package.json":'{"imports":{"#int/*":"./src/*.ts","#dep":"plain"}}',"/v/pkgimp/src/z.ts":"","/v/pkgimp/src/a.ts":"",
}
A="/v/src/a.ts"
cases=[
 ("relative-ts","./b.ts",A,R("/v/src/b.ts")),
 ("relative-js-to-ts","./b.js",A,R("/v/src/b.ts")),
 ("relative-extensionless","./b",A,R("/v/src/b.ts")),
 ("relative-tsx","./c",A,R("/v/src/c.tsx")),
 ("relative-declaration","./d",A,R("/v/src/d.d.ts")),
 ("relative-js-file","./e.js",A,R("/v/src/e.js")),
 ("relative-json","./data.json",A,R("/v/src/data.json")),
 ("relative-mts-alias","./mjs.mjs",A,R("/v/src/mjs.mts")),
 ("relative-cts-alias","./cjs.cjs",A,R("/v/src/cjs.cts")),
 ("emoji-path","./🧪️tests/🟦️.ts",A,R("/v/src/🧪️tests/🟦️.ts")),
 ("emoji-path-without-selector","./🧪tests/🟦.ts",A,U("relative")),
 ("directory-index","./dir",A,R("/v/src/dir/index.ts")),
 ("directory-slash","./dir/",A,R("/v/src/dir/index.ts"),False),
 ("directory-manifest-main","./pkgdir",A,R("/v/src/pkgdir/lib/main.ts")),
 ("parent-directory","../src/b",A,R("/v/src/b.ts")),
 ("missing-relative","./nope",A,U("relative")),
 ("missing-with-extension","./nope.ts",A,U("relative")),
 ("wrong-case","./case",A,U("relative")),
 ("right-case","./Case",A,R("/v/src/Case.ts")),
 ("query-suffix","./data.json?raw",A,R("/v/src/data.json"),False),
 ("asset-runtime-only","./asset.css",A,R("/v/src/asset.css"),False),
 ("alias-star","@app/b",A,R("/v/src/b.ts")),
 ("alias-exact","@lib",A,R("/v/src/dir/index.ts")),
 ("alias-without-target","@none/x",A,U("package-missing")),
 ("alias-through-extends","~/x","/v/nested/y.ts",R("/v/nested/lib/x.ts")),
 ("base-paths-through-extends","@base/b","/v/nested2/y.ts",R("/v/src/b.ts")),
 ("base-url-bare","src/b",A,R("/v/src/b.ts")),
 ("package-main","plain",A,R("/v/node_modules/plain/index.d.ts")),
 ("package-subpath","plain/sub/thing",A,R("/v/node_modules/plain/sub/thing.d.ts")),
 ("package-types-field","typed",A,R("/v/node_modules/typed/types/index.d.ts")),
 ("package-types-scope","onlytypes",A,R("/v/node_modules/@types/onlytypes/index.d.ts")),
 ("exports-types-first","@scoped/pkg",A,R("/v/node_modules/@scoped/pkg/t/main.d.ts"),False),
 ("package-missing","nopkg",A,U("package-missing")),
 ("package-entry-missing","noentry",A,U("package-entry")),
 ("package-subpath-missing","plain/nothing",A,U("package-entry")),
 ("builtin-prefixed","node:fs",A,B,False),("builtin-bare","fs",A,B,False),("builtin-subpath","fs/promises",A,B,False),("builtin-bun-test","bun:test",A,B,False),("builtin-bun","bun",A,B,False),
 ("external-url","https://example.test/x.js",A,X,False),("external-virtual","virtual:thing",A,X,False),
 ("imports-pattern","#int/z","/v/pkgimp/src/a.ts",R("/v/pkgimp/src/z.ts")),
 ("imports-package","#dep","/v/pkgimp/src/a.ts",R("/v/node_modules/plain/index.d.ts")),
 ("imports-missing","#nothing","/v/pkgimp/src/a.ts",U("relative")),
]
res_cases=[]
for c in cases:
    cid,spec,frm,exp=c[:4];oracle=c[4] if len(c)>4 else True
    res_cases.append({"id":cid,"specifier":spec,"from":frm,"expect":exp,"oracle":oracle})
# exports cases on the scoped package are named by their real specifier
scoped={"/v/node_modules/@scoped/pkg/package.json":tree["/v/node_modules/@scoped/pkg/package.json"]}
for cid,spec,exp in [("exports-root","@scoped/pkg",R("/v/node_modules/@scoped/pkg/t/main.d.ts")),("exports-subpath","@scoped/pkg/feature",R("/v/node_modules/@scoped/pkg/f/feature.d.ts")),("exports-pattern","@scoped/pkg/utils/a",R("/v/node_modules/@scoped/pkg/u/a.d.ts")),("exports-blocked","@scoped/pkg/hidden",U("package-entry")),("exports-unlisted","@scoped/pkg/t/main.d.ts",U("package-entry")),("exports-import-condition","@scoped/pkg/only-import",R("/v/node_modules/@scoped/pkg/m/imp.d.mts"))]:
    res_cases.append({"id":cid,"specifier":spec,"from":A,"expect":exp,"oracle":True})
res_cases=[c for c in res_cases if c["id"]!="exports-types-first"]
nomod={"/v/src/a.ts":"","/v/src/b.ts":""}
groups=[{"id":"tree","files":tree,"cases":res_cases},
 {"id":"no-modules","files":nomod,"cases":[
  {"id":"bare-unchecked","specifier":"react","from":"/v/src/a.ts","expect":K,"oracle":False},
  {"id":"relative-still-checked","specifier":"./b","from":"/v/src/a.ts","expect":R("/v/src/b.ts"),"oracle":True},
  {"id":"relative-still-refused","specifier":"./c","from":"/v/src/a.ts","expect":U("relative"),"oracle":True}]}]
specs=[
 ("static-forms",'import a from "./a.ts";\nimport {b} from \'./b\';\nimport "./side";\nexport * from "./c";\nexport {d} from "./d";\nimport type {T} from "./t";\nimport e,{f} from"./e";',[("./a.ts",1,"static"),("./b",2,"static"),("./side",3,"static"),("./c",4,"static"),("./d",5,"static"),("./t",6,"static"),("./e",7,"static")],True),
 ("dynamic-and-require",'const x=await import("./x");\nconst y=require("y");\nimport z=require("./z");',[("./x",1,"dynamic"),("y",2,"require"),("./z",3,"require")],True),
 ("comments-and-strings-never-count",'// import q from "./nope";\n/* import("./nope2") */\nconst s="import z from \'./nope3\'";\nconst t=\'from "./nope4"\';',[],True),
 ("template-literal-text-never-counts","const t=`import(\"./nope4\") ${await import(\"./yes\")} tail`;",[("./yes",1,"dynamic")],True),
 ("regex-literal-with-quotes","const r=/[\"']/g;\nimport u from \"./after-regex\";",[("./after-regex",2,"static")],True),
 ("division-is-no-regex","const q=a/b/c;\nimport d from \"./d2\";",[("./d2",2,"static")],True),
 ("member-calls-are-no-imports",'x.import("./no");\nx.require("./no2");\nobj.from("./no3");\nconst r=require.resolve("./no4");',[],False),
 ("escapes-decode",'import a from "./\\u0061b";\nimport c from "./\\x63d";',[("./ab",1,"static"),("./cd",2,"static")],False),
 ("emoji-specifier",'import a from "./🧪️tests/🟦️.ts";',[("./🧪️tests/🟦️.ts",1,"static")],True),
 ("export-star-as-namespace",'export * as ns from "./ns";',[("./ns",1,"static")],False),
 ("ambient-and-computed-are-no-imports",'declare module "ambient" {}\nconst n="a";\nimport(`./a${n}`);\nimport(n);',[],True),
 ("minified-single-line",'import{a}from"./m1";export{b}from"./m2";const c=()=>import("./m3");',[("./m1",1,"static"),("./m2",1,"static"),("./m3",1,"dynamic")],True),
]
hints=[("case","./B.ts","/v/src/a.ts","./b.ts"),("selector","./🧪️tests/🟦.ts","/v/src/a.ts","./🧪️tests/🟦️.ts"),("extension-swap","./b.js","/v/src/a.ts",None),("nothing-near","./nothing","/v/src/a.ts",None),("case-directory","./DIR/index.ts","/v/src/a.ts",None)]
RUST=[]
def crate(i,files,checked,expect,registered=None,**kw):
    RUST.append({"id":i,"files":files,"checked":checked,"expect":expect,"registered":registered or {}})
lib1="\n".join(["mod plain;","mod folder;","mod gone;",'#[path = "elsewhere/x.rs"]',"mod attr;",'#[path = "nowhere.rs"]',"mod attrgone;","#[cfg(test)]","mod guarded;","pub mod inline { mod deep; }",'#[path = "."]',"mod dot { mod flat; }","// mod commented;",'const S: &str = "mod instring;";','const R: &str = r#"mod inraw;"#;',"/* mod blocked; /* nested */ mod blocked2; */",""])
crate("mod-files",{"/v/c/Cargo.toml":'[package]\nname = "demo"\n[lib]\npath = "src/lib.rs"\n',"/v/c/src/lib.rs":lib1,"/v/c/src/plain.rs":"","/v/c/src/folder/mod.rs":"","/v/c/src/elsewhere/x.rs":"","/v/c/src/flat.rs":""},["/v/c/src/lib.rs"],[{"file":"c/src/lib.rs","code":"rust.mod.missing","line":3,"subject":"gone","hint":"c/src/gone.rs"},{"file":"c/src/lib.rs","code":"rust.mod.missing","line":7,"subject":"attrgone","hint":"c/src/nowhere.rs"},{"file":"c/src/lib.rs","code":"rust.mod.missing","line":10,"subject":"deep","hint":"c/src/inline/deep.rs"}])
lib2="\n".join(["pub mod a;","pub mod b { pub fn f() {} pub struct S; pub mod c { pub fn g() {} } }","pub use a::reexported;","use crate::a::item;","use crate::a::missing;","use crate::b::{f, S, c::g};","use crate::b::nope;","use crate::b::c::{g, h};","use crate::zzz::deep;","use crate::reexported;","use crate::b::S as Alias;","use std::collections::HashMap;","use self::a::item;","use crate::a::private_use;",""])
crate("use-paths",{"/v/u/Cargo.toml":'[package]\nname = "uses"\n[lib]\npath = "src/lib.rs"\n',"/v/u/src/lib.rs":lib2,"/v/u/src/a.rs":"pub fn item() {}\npub fn reexported() {}\nuse crate::b::f as private_use;\n"},["/v/u/src/lib.rs"],[{"file":"u/src/lib.rs","code":"rust.use.unresolved","line":5,"subject":"a::missing"},{"file":"u/src/lib.rs","code":"rust.use.unresolved","line":7,"subject":"b::nope"},{"file":"u/src/lib.rs","code":"rust.use.unresolved","line":8,"subject":"b::c::h"},{"file":"u/src/lib.rs","code":"rust.use.unresolved","line":9,"subject":"zzz::deep"},{"file":"u/src/lib.rs","code":"rust.use.unresolved","line":14,"subject":"a::private_use"}])
crate("lenient-modules",{"/v/l/Cargo.toml":'[package]\nname = "lenient"\n[lib]\npath = "src/lib.rs"\n',"/v/l/src/lib.rs":"use crate::q::anything;\nuse crate::more::stuff;\nmod q;\nmod more;\n","/v/l/src/q.rs":"pub use other::*;\n","/v/l/src/more.rs":"macro_rules! make { () => {}; }\nmake!();\n"},["/v/l/src/lib.rs"],[])
crate("non-mod-rs-children",{"/v/n/Cargo.toml":'[package]\nname = "nested"\n[lib]\npath = "src/lib.rs"\n',"/v/n/src/lib.rs":"mod a;\n","/v/n/src/a.rs":"mod b;\nmod c;\n","/v/n/src/a/b.rs":"use crate::missing_top;\nuse crate::a::b;\n"},["/v/n/src/a.rs","/v/n/src/a/b.rs"],[{"file":"n/src/a.rs","code":"rust.mod.missing","line":2,"subject":"c","hint":"n/src/a/c.rs"},{"file":"n/src/a/b.rs","code":"rust.use.unresolved","line":1,"subject":"missing_top"}])
crate("file-outside-any-tree",{"/v/o/src/orphan.rs":"mod x;\nmod y;\nuse crate::zz;\n","/v/o/src/orphan/x.rs":""},["/v/o/src/orphan.rs"],[{"file":"o/src/orphan.rs","code":"rust.mod.missing","line":2,"subject":"y","hint":"o/src/y.rs"}])
crate("workspace-membership",{"/v/r/Cargo.toml":'[package]\nname = "lonely"\n[lib]\npath = "src/lib.rs"\n',"/v/r/src/lib.rs":"\n","/v/w/Cargo.toml":'[package]\nname = "member"\n',"/v/w/src/lib.rs":"\n"},["/v/r/Cargo.toml","/v/r/src/lib.rs","/v/w/Cargo.toml"],[{"file":"r/Cargo.toml","code":"rust.crate.unregistered","line":None,"subject":"lonely"},{"file":"r/src/lib.rs","code":"rust.crate.unregistered","line":None,"subject":"lonely"}],registered={"r/Cargo.toml":False,"w/Cargo.toml":True})
crate("path-out-of-folder",{"/v/shared/📦️packages/🦀️rust/Cargo.toml":'[package]\nname = "outside"\n[lib]\npath = "../../🦀️.rs"\n',"/v/shared/🦀️.rs":'#[path = "sub/🦀️.rs"]\nmod sub;\nmod absent;\n',"/v/shared/sub/🦀️.rs":"use crate::absent;\nuse crate::sub;\nuse crate::sub::nope;\n"},["/v/shared/🦀️.rs","/v/shared/sub/🦀️.rs"],[{"file":"shared/🦀️.rs","code":"rust.mod.missing","line":3,"subject":"absent","hint":"shared/absent.rs"},{"file":"shared/sub/🦀️.rs","code":"rust.use.unresolved","line":3,"subject":"sub::nope"}])
owners=[{"name":"@s/a","root":"m/a","manifest":"m/a/📋️project.json"},{"name":"@s/b","root":"m/a/b","manifest":"m/a/b/📋️project.json"},{"name":"@s/gone","root":"m/gone","manifest":"m/gone/📋️project.json"},{"name":"@s/nomanifest","root":"m/nm","manifest":"m/nm/📋️project.json"}]
ofiles={"/v/m/a/📋️project.json":"{}","/v/m/a/x.ts":"","/v/m/a/b/📋️project.json":"{}","/v/m/a/b/y.ts":"","/v/m/c/z.ts":"","/v/m/nm/q.ts":"","/v/m/new/📋️project.json":"{}","/v/.🧬semio/t/📋️project.json":"{}","/v/📋️build-owners.json":json.dumps({"version":1,"owners":owners}),"/v/m/long/"+"x"*260+".ts":""}
registry={"owners":owners,"files":ofiles,"owner-of":[("m/a/x.ts","@s/a"),("m/a/b/y.ts","@s/b"),("m/a/b/deeper/q.ts","@s/b"),("m/c/z.ts",None),("m/a/📋️project.json","@s/a")],
 "checks":[
  {"file":"m/a/x.ts","expect":[]},
  {"file":"m/nm/q.ts","expect":[{"code":"registry.owner.stale","subject":"@s/nomanifest"}]},
  {"file":"m/new/📋️project.json","expect":[{"code":"registry.owner.missing","subject":"m/new/📋️project.json"}]},
  {"file":".🧬semio/t/📋️project.json","expect":[]},
  {"file":"📋️build-owners.json","expect":[{"code":"registry.owner.stale","subject":"@s/gone"},{"code":"registry.owner.stale","subject":"@s/nomanifest"}]},
  {"file":"m/a/gone.ts","expect":[{"code":"file.missing","subject":"m/a/gone.ts"}]},
  {"file":"m/long/"+"x"*260+".ts","expect":[{"code":"path.too-long","subject":str(len("m/long/"+"x"*260+".ts"))},{"code":"path.component-too-long","subject":"x"*260+".ts"}]}]}
fx={"version":1,"resolution":groups,"specifiers":[{"id":i,"source":s,"expect":[{"specifier":a,"line":b,"form":c} for a,b,c in e],"oracle":o} for i,s,e,o in specs],"hints":[{"id":i,"specifier":s,"from":f,"expect":e} for i,s,f,e in hints],"rust":RUST,"registry":registry}
json.dump(fx,open(out,"w",encoding="utf8"),ensure_ascii=False,indent=1);open(out,"a").write("\n")
print("cases",sum(len(g["cases"]) for g in groups))
