import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const path="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🦀️.rs",before=readFileSync(path,"utf8"),old="use semio_framework_pack::snapshot::ArtifactPack;",next="use crate::pack::snapshot::ArtifactPack;";
if(before.split(old).length!==3||before.includes(next))throw Error("BRep pack trait sites changed");
const after=before.replaceAll(old,next),output=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","brep-pack-alias.patch");mkdirSync(dirname(output),{recursive:true});writeFileSync(output,createPatch(path,before,after,"live","proposed"));console.log(`staged ${output}`);
