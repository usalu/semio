import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-issued-ifc4-row-lending-delta";
const old="51bb4eb1f3232689a6ea0f69083f00e4dadbf8089b918c50dd12097ca47fa451",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");
if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-paid-ifc2x3-first-site-root-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("canonical object changed");
const a="    /// 📥️ Moves the finished IFC4 graph into its provider preflight after admission.";
const insertion=`    /// 📖️ Lends one row of the finished IFC4 graph under the issued source and caller budget.
    pub fn ifc4_row_for_issued_source<'a>(
        &'a self, read: &'a IfcSnapshotRead, revision: [u8; 32], ordinal: usize,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<Option<&'a Part21Instance>>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        cx.original_source_parent()?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 row lending cancelled").into()); }
        if !read.commit_authority_matches(cx.generation().0, revision) { return Err(ValueError::invariant("IFC4 row source authority changed").into()); }
        if self.schema != Schema::Ifc4 { return Err(ValueError::invariant("IFC4 row source schema changed").into()); }
        if !cx.charge_work_unit() { return Ok(None); }
        let document = self.document_for_issued_source(read).map_err(ValueError::invariant)?;
        if ordinal > document.instances.len() { return Err(ValueError::invariant("IFC4 row ordinal exceeds graph").into()); }
        Ok(Some(document.instances.get(ordinal)))
    }

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insertion+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
