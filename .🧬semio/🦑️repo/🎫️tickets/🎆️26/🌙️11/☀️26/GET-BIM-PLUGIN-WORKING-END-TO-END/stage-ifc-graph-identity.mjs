import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-issued-ifc-graph-identity-delta";
const old="2b9bdc33e8c30f8d61d438842fca397c0da59beb562b5034deae1210eaf0d7a4",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-paid-stdio-ifc4-issued-text-after-zone-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="    /// 📥️ Moves the finished IFC4 graph into its provider preflight after admission.";
const insert=`    /// 🪪️ Returns the stable graph identity only to its original issued read.
    pub fn identity_for_issued_source(&self, read: &IfcSnapshotRead) -> Result<usize, String> {
        self.document_for_issued_source(read)?;
        Ok(self.identity)
    }

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
