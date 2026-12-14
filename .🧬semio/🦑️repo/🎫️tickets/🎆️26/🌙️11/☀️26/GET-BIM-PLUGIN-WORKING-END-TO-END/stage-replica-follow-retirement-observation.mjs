
import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";

const root="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/";
const name="replica-follow-one-retirement-read-1341";
const output=join(import.meta.dir,"🗑️generated",name);
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const replacements=[
    ["🦀️.rs",[
        ["    pub(crate) fn repair_register_gap(&mut self) -> usize {","    fn repair_retired_register_gap(&mut self) -> usize {"],
        ["        if self.open_queue() > 0 || !self.own_retired() || !self.register_lag() || !self.rebaseline_caught_up() { return 0; }",
         "        if self.open_queue() > 0 || !self.register_lag() || !self.rebaseline_caught_up() { return 0; }"]
    ]],
    ["🛬️follow/🦀️.rs",[
        ["        self.receive_only = self.own_retired() || self.rebaseline_active();",
         "        let retired = self.own_retired();\n        self.receive_only = retired || self.rebaseline_active();"],
        ["        self.repair_register_gap();","        if retired { self.repair_retired_register_gap(); }"]
    ]]
];
const rustfmt=Bun.which("rustfmt")??join(process.env.CARGO_HOME??join(homedir(),".cargo"),"bin",process.platform==="win32"?"rustfmt.exe":"rustfmt");
const edits=[];
for(const [file,changes] of replacements){
    const path=root+file;
    const before=readFileSync(path,"utf8");
    let source=before;
    for(const [old,replacement] of changes){
        if(source.split(old).length!==2)throw Error("Replica turn source changed: "+path);
        source=source.replace(old,replacement);
    }
    const check=Bun.spawnSync([rustfmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source)});
    if(check.exitCode!==0)throw Error(check.stderr.toString());
    const live=sha(before);
    if(sha(readFileSync(path))!==live)throw Error("Replica preimage moved during staging: "+path);
    edits.push({row:[path,live,live,sha(source)],source});
}
mkdirSync(output);
mkdirSync(join(output,"objects"));
for(const {row,source} of edits)writeFileSync(join(output,"objects",row[3]),source,{flag:"wx"});
const manifest=JSON.stringify(edits.map(x=>x.row),null,2)+"\n";
writeFileSync(join(output,"updates.json"),manifest,{flag:"wx"});
console.log(JSON.stringify({name,digest:sha(manifest),files:edits.length}));
