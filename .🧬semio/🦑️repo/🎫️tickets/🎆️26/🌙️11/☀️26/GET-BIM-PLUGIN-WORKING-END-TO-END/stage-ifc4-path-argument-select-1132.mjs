import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-stdio-ifc4-path-argument-select-1132-delta";
const old="235eba6c74b3356a12838da1783de80cf3c1edacba590a3eedfd11310fbaaf7e",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-paid-stdio-header-path-after-wall-usage-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="    /// ⬇️ Selects one child under a list or typed wrapper.";
const insert=`    /// ↔️ Selects another argument of the same immutable entity or header root.
    pub fn select_argument(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, argument: usize, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 value path cancelled").into()); }
        if self.depth != 0 { return Err(ValueError::invariant("issued IFC4 argument selection requires root depth").into()); }
        if !cx.charge_work_unit() { return Ok(false); }
        let document = graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        let arguments = match self.root {
            IssuedIfc4ValueRoot::Instance { row, entity } => document.instances.get(row).and_then(|row| row.entities.get(entity)).map(|(_, arguments)| arguments),
            IssuedIfc4ValueRoot::Header(IssuedIfc4HeaderRecord::Description) => Some(&document.header.file_description),
            IssuedIfc4ValueRoot::Header(IssuedIfc4HeaderRecord::Name) => Some(&document.header.file_name),
            IssuedIfc4ValueRoot::Header(IssuedIfc4HeaderRecord::Schema) => Some(&document.header.file_schema),
        }.ok_or_else(|| ValueError::invariant("issued IFC4 value root changed"))?;
        if argument >= arguments.len() { return Err(ValueError::invariant("issued IFC4 argument index outside root").into()); }
        if !cx.charge_retained_item(size_of::<usize>(), 0, 0)? { return Ok(false); }
        self.argument = argument; Ok(true)
    }

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
