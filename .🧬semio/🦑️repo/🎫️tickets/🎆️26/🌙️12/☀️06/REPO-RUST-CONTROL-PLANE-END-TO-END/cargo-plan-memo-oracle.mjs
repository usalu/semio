import {createHash} from "node:crypto";
const protocol={environment:{prefixes:["CARGO_","RUST"],names:["HOME","PATH"],excludedNames:["CARGO_MAKEFLAGS","CARGO_BUILD_JOBS"]}};
function key(material){
 const rule=protocol.environment,environment=Object.entries(material.environment).filter(([name,value])=>value!==undefined&&(rule.names.includes(name)||rule.prefixes.some(prefix=>name.startsWith(prefix)))&&!rule.excludedNames.includes(name)).sort(([a],[b])=>a<b?-1:a>b?1:0);
 return createHash("sha256").update(JSON.stringify([1,material.program,material.prefix,material.args,material.cwd,material.workspaceRoot,material.configurationDigest,material.compiler,material.cargo,environment])).digest("hex");
}
const cases=[
 {program:"/usr/bin/cargo",prefix:[],args:["check","-p","a"],cwd:"/work/🧬️semio",workspaceRoot:"/work/🧬️semio",configurationDigest:"abc",compiler:"deadbeef",cargo:"/usr/bin/cargo",environment:{PATH:"/bin",HOME:"/h",CARGO_HOME:"/c",RUSTFLAGS:"-Zx",CARGO_MAKEFLAGS:"j",CARGO_BUILD_JOBS:"2",OTHER:"x",RUSTC:"rustc"}},
 {program:"cargo",prefix:["+nightly"],args:[],cwd:"/",workspaceRoot:"/",configurationDigest:"",compiler:"",cargo:"",environment:{}},
];
console.log(JSON.stringify(cases.map(c=>({material:c,key:key(c)})),null,1));
