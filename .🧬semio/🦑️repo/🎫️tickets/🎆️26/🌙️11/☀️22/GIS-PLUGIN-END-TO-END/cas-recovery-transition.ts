import {readFileSync,writeFileSync,rmSync} from "node:fs";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const edit=(path:string,change:(text:string)=>string)=>{const before=readFileSync(base+path,"utf8"),after=change(before);if(before===after)throw Error(path);writeFileSync(base+path,after);};
edit("🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts",s=>s.replace(/^import \{requestCasVolumeCompactionV1\}.*\n/m,"").replace(/   case "cas-volume":return\{\.\.\.base,measure:async\(\)=>0,collect:async\(\{signal\}\)=>\{\n    if\(process\.platform!=="darwin"\|\|dryRun\)return 0;\n    requestCasVolumeCompactionV1\(root\);\n    return 0;\n   \}\};\n/,""));
edit("🌡️host-capacity/🧹️disk-recovery/🟦️.ts",s=>s.replace('|"cas-volume"',""));
edit("🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json",s=>s.replace(/^        \{"id": "cas-volume".*\n/m,"").replace('"cas-volume", ',""));
rmSync(base+"🗄️cas/🧊️volume/🗜️compact",{recursive:true});
