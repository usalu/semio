import fs from "node:fs";
import crypto from "node:crypto";
const ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/";
const files=["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs","✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs"];
const hashes=["45d501cc92d3d16fcc8147b819baaa3cec83afcac2900ab33cd82975542dc4b6","aeb9211e06c9e06826c5364b8913553ad65589d7cf28e2a12461b97109b88c46"];
const contents=files.map((p,i)=>{const s=fs.readFileSync(p,"utf8");if(crypto.createHash("sha256").update(s).digest("hex")!==hashes[i])throw Error("source changed: "+p);return s});
function replaceOnce(i,a,b){const s=contents[i];if(s.indexOf(a)<0||s.indexOf(a)!==s.lastIndexOf(a))throw Error("anchor "+a);contents[i]=s.replace(a,b)}
const helper=`fn guarded_picker_declarations_valid(tools: &BTreeSet<&str>, publication: &BTreeMap<&str, &[ArtifactToolPublicationLane]>, declarations: &[(&str, u64, &str)]) -> bool {
    let mut seen = BTreeSet::new();
    declarations.iter().all(|(tool, _, completion)| tools.contains(tool) && seen.insert(*tool) && !completion.trim().is_empty() && publication.get(tool).is_some_and(|lanes| *lanes == [ArtifactToolPublicationLane::HostOnly]))
}

`;
replaceOnce(0,"/// 🔐️ A plugin factory",helper+"/// 🔐️ A plugin factory");
replaceOnce(0,"    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[];","    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[];\\n    const GUARDED_PICKERS: &'static [(&'static str, u64, &'static str)] = &[];".replace("\\n","\n"));
replaceOnce(0,"    pub publication_lanes: &'static [ArtifactToolPublicationLane],\\n    pub latest_wins_target:".replace("\\n","\n"),"    pub publication_lanes: &'static [ArtifactToolPublicationLane],\\n    pub guarded_picker: Option<(u64, &'static str)>,\\n    pub latest_wins_target:".replaceAll("\\n","\n"));
replaceOnce(0,"        if factory.classification() != semio_framework::InteractiveJobClassification::Migrated {","        if !guarded_picker_declarations_valid(&expected, &publication, F::GUARDED_PICKERS) {\\n            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new(\"interactive-job.guarded-picker\"), \"invalid guarded picker declaration\"));\\n        }\\n        if factory.classification() != semio_framework::InteractiveJobClassification::Migrated {".replaceAll("\\n","\n"));
replaceOnce(0,"                    publication_lanes,\\n                    latest_wins_target:".replace("\\n","\n"),"                    publication_lanes,\\n                    guarded_picker: F::GUARDED_PICKERS.iter().find(|(tool, _, _)| *tool == key.tool_id).map(|(_, request, completion)| (*request, *completion)),\\n                    latest_wins_target:".replaceAll("\\n","\n"));
// key is moved earlier in the struct: compute the row value before constructing it.
replaceOnce(0,"            self.registrations.insert(\\n".replace("\\n","\n"),"            let guarded_picker = F::GUARDED_PICKERS.iter().find(|(tool, _, _)| *tool == key.tool_id).map(|(_, request, completion)| (*request, *completion));\\n            self.registrations.insert(\\n".replaceAll("\\n","\n"));
replaceOnce(0,"                    guarded_picker: F::GUARDED_PICKERS.iter().find(|(tool, _, _)| *tool == key.tool_id).map(|(_, request, completion)| (*request, *completion)),","                    guarded_picker,");
replaceOnce(1,"    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = RASTER_PUBLICATION_CONTRACTS;","    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = RASTER_PUBLICATION_CONTRACTS;\\n    const GUARDED_PICKERS: &'static [(&'static str, u64, &'static str)] = &[(\"importPng\", 0x5253504e, \"importPngFile\")];".replace("\\n","\n"));
const fixture=JSON.parse(fs.readFileSync(ticket+"guarded-picker-registry.fixture.json","utf8"));
const q=s=>JSON.stringify(s);const v=a=>"vec!["+a.map(q).join(",")+"]";
const tests=fixture.map(x=>`{ let tools: BTreeSet<&str> = ${v(x.tools)}.into_iter().collect(); let host: BTreeSet<&str> = ${v(x.host)}.into_iter().collect(); let publication: BTreeMap<&str, &[ArtifactToolPublicationLane]> = tools.iter().map(|t| (*t, if host.contains(t) { &[ArtifactToolPublicationLane::HostOnly][..] } else { &[ArtifactToolPublicationLane::Artifact][..] })).collect(); let declarations = vec![${x.decls.map(d=>`(${q(d[0])}, ${d[1]}u64, ${q(d[2])})`).join(",")}]; assert_eq!(guarded_picker_declarations_valid(&tools, &publication, &declarations), ${x.ok}, ${q(x.name)}); }`).join("\n");
const rs=`use std::collections::{BTreeMap,BTreeSet};\n#[derive(PartialEq,Eq)] enum ArtifactToolPublicationLane { HostOnly, Artifact }\n${helper}\nfn main(){\n${tests}\n}\n`;
fs.mkdirSync(ticket+"🗑️generated",{recursive:true});fs.writeFileSync(ticket+"🗑️generated/guarded-picker-registry-test.rs",rs);fs.writeFileSync(ticket+"🗑️generated/guarded-picker-registry-candidate.json",JSON.stringify(files.map((path,i)=>({path,base:hashes[i],sha256:crypto.createHash("sha256").update(contents[i]).digest("hex")})),null,2));
console.log("source-bound candidates in memory; extracted exact validator and fixture test generated");
