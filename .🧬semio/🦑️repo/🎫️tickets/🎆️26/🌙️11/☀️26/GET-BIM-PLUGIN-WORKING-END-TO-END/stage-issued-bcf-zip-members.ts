import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),source=join(generated,"zea-house-bcf-paged-viewpoint");
const target=join(generated,"house-bcf-zip-members");
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
function replace(body:string,before:string,after:string):string {
  if(body.split(before).length!==2)throw Error("Unexpected transition scope for "+before);
  return body.replace(before,()=>after);
}
function section(body:string,start:string,end:string,edit:(input:string)=>string):string {
  const a=body.indexOf(start),b=body.indexOf(end,a+start.length);
  if(a<0||b<=a||body.indexOf(start,a+1)>=0)throw Error("Moved source section "+start);
  return body.slice(0,a)+edit(body.slice(a,b))+body.slice(b);
}
const ordinary=[
 ["Version","OriginalBcfPagedVersion"],
 ["Markup","OriginalBcfPagedMarkup"],
 ["Viewpoint","OriginalBcfPagedViewpoint"],
];
const sourceEnum=ordinary.map(([name,type])=>`    ${name}(Option<${type}>),`).join("\n");
const lookup=(expr:string)=>ordinary.map(([name])=>`            Self::${name}(Some(owner)) => Some(${expr}),`).join("\n");
const returnArms=ordinary.map(([name,type])=>`            Self::${name}(owner) => ${type}::close_slot(owner, graph, read, cx),`).join("\n");
const sourceOwner=`type BcfMemberBytes = semio_framework_value::PagedList<u8, { usize::MAX }>;

enum BcfZipSource {
${sourceEnum}
}
impl BcfZipSource {
    fn authority(&self) -> Option<&OriginalBcfVersion> {
        match self {
${lookup("&owner.authority")}
            _ => None,
        }
    }

    fn body_slot(&mut self) -> Option<&mut Option<BcfMemberBytes>> {
        match self {
${lookup("&mut owner.body")}
            _ => None,
        }
    }

    fn close(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        match self {
${returnArms}
        }
    }
}

fn bcf_member_name_matches(name: &str, topic: &[u8; 36], viewpoint: Option<&[u8; 36]>) -> bool {
    let Some(suffix) = name.as_bytes().strip_prefix(topic).and_then(|bytes| bytes.strip_prefix(b"/")) else {
        return false;
    };
    match viewpoint {
        Some(guid) => suffix.strip_prefix(guid) == Some(b".bcfv".as_slice()),
        None => suffix == b"markup.bcf",
    }
}

`;
const receive=`    pub fn receive_version(out: &mut Option<Self>, source: &mut Option<OriginalBcfPagedVersion>, name: &mut Option<std::sync::Arc<String>>, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let owner = source.as_ref().ok_or_else(|| semio_framework_value::ValueError::invariant("BCF paged version missing"))?;
        owner.authority.check(graph, read, cx)?;
        if !owner.complete() || name.as_deref().map(String::as_str) != Some(BCF_VERSION_NAME) {
            return Err(semio_framework_value::ValueError::invariant("BCF version member source changed").into());
        }
        Self::receive_member(out, source, name, 0, cx, |owner| &mut owner.body, |source| BcfZipSource::Version(Some(source)))
    }

    pub fn receive_markup(out: &mut Option<Self>, source: &mut Option<OriginalBcfPagedMarkup>, name: &mut Option<std::sync::Arc<String>>, offset: usize, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        let owner = source.as_ref().ok_or_else(|| ValueError::invariant("BCF paged markup missing"))?;
        owner.authority.check(graph, read, cx)?;
        let topic = owner.markup.as_ref().and_then(|markup| markup.topic_guid.as_ref()).ok_or_else(|| ValueError::invariant("BCF markup topic GUID missing"))?;
        if !owner.complete() || !name.as_deref().is_some_and(|name| bcf_member_name_matches(name, topic, None)) {
            return Err(ValueError::invariant("BCF markup member source changed").into());
        }
        Self::receive_member(out, source, name, offset, cx, |owner| &mut owner.body, |source| BcfZipSource::Markup(Some(source)))
    }

    pub fn receive_viewpoint(out: &mut Option<Self>, source: &mut Option<OriginalBcfPagedViewpoint>, name: &mut Option<std::sync::Arc<String>>, offset: usize, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        let owner = source.as_ref().ok_or_else(|| ValueError::invariant("BCF paged viewpoint missing"))?;
        owner.authority.check(graph, read, cx)?;
        let viewpoint = owner.viewpoint.as_ref().ok_or_else(|| ValueError::invariant("BCF viewpoint identity missing"))?;
        let topic = viewpoint.topic_guid.as_ref().ok_or_else(|| ValueError::invariant("BCF viewpoint topic GUID missing"))?;
        if !owner.complete() || !name.as_deref().is_some_and(|name| bcf_member_name_matches(name, topic, Some(&viewpoint.guid))) {
            return Err(ValueError::invariant("BCF viewpoint member source changed").into());
        }
        Self::receive_member(out, source, name, offset, cx, |owner| &mut owner.body, |source| BcfZipSource::Viewpoint(Some(source)))
    }

    fn receive_member<S>(
        out: &mut Option<Self>,
        source: &mut Option<S>,
        name: &mut Option<std::sync::Arc<String>>,
        offset: usize,
        cx: &mut semio_framework_job::StepContext<'_>,
        body_slot: impl FnOnce(&mut S) -> &mut Option<BcfMemberBytes>,
        retain_source: impl FnOnce(S) -> BcfZipSource,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BCF ZIP member cancelled").into()); }
        if out.is_some() { return Err(ValueError::invariant("BCF ZIP member destination occupied").into()); }
        let binding = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?);
        let copy = size_of::<Option<Self>>();
        let grant = cx.retained_grant();
        if grant.maximum_items < 3 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            let nested_grant = semio_framework_value::RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - copy, ..grant };
            let mut nested = effect.nested(nested_grant);
            let body = body_slot(source.as_mut().expect("validated BCF source"));
            match semio_framework_deflate::zip_archive::IssuedDeflatedEntry::admit(name, body, binding, offset, &mut nested) {
                Ok(Some((entry, mut progress))) => {
                    progress.copied_items += 1;
                    progress.copied_bytes += copy;
                    *out = Some(Self { source: retain_source(source.take().expect("validated BCF source")), entry: Some(entry), binding, pending: None, ready: false, closing: false, central_taken: false });
                    Ok(RetainedCloneStep::Complete(progress))
                },
                Ok(None) => Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())),
                Err(error) => Err(error),
            }
        })? else { return Ok(false); };
        semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(out.is_some())
    }

    pub fn take_viewpoint(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<OriginalBcfViewpointOpening>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if !self.complete() || !self.central_taken {
            return Err(ValueError::invariant("BCF markup ZIP member incomplete").into());
        }
        let BcfZipSource::Markup(Some(source)) = &mut self.source else {
            return Err(ValueError::invariant("BCF ZIP member has no markup predecessor").into());
        };
        source.receive_viewpoint(graph, read, cx)
    }

`;
function sourcePatch(body:string):string {
  body=section(body,"pub struct OriginalBcfMarkup {","enum BcfViewpointPhase",source=>{
    source=replace(source,"    ordinal: usize,\n    phase:", "    ordinal: usize,\n    topic_guid: Option<[u8; 36]>,\n    phase:");
    source=replace(source,"Ok(Some(Self { authority, ordinal, phase:", "Ok(Some(Self { authority, ordinal, topic_guid: None, phase:");
    source=replace(source,"                if priority.is_none() {",`                if self.topic_guid.is_none() {
                    let header = cursor.as_ref().and_then(|prefix| prefix.header.as_ref())
                        .ok_or_else(|| ValueError::invariant("BCF markup topic GUID missing"))?;
                    if !cx.charge_retained_item(size_of::<[u8; 36]>(), 0, 0)? { return Ok(None); }
                    self.topic_guid = Some(header.result);
                    return Ok(None);
                }
                if priority.is_none() {`);
    source=replace(source,"        OriginalBcfViewpointOpening::receive(close, graph, read, cx)",`        let topic_guid = self.topic_guid.ok_or_else(|| semio_framework_value::ValueError::invariant("BCF markup topic GUID missing"))?;
        Ok(OriginalBcfViewpointOpening::receive(close, graph, read, cx)?.map(|mut opening| {
            opening.topic_guid = Some(topic_guid);
            opening
        }))`);
    return source;
  });
  body=section(body,"pub struct OriginalBcfViewpointOpening {","pub struct OriginalBcfProductLookup",source=>{
    source=replace(source,"ordinal: usize, selection: bool, part:", "ordinal: usize, topic_guid: Option<[u8; 36]>, selection: bool, part:");
    return replace(source," ordinal, selection, part:"," ordinal, topic_guid: None, selection, part:");
  });
  body=section(body,"pub struct OriginalBcfViewpoint {","/// 📥️ Holds the issued version byte",source=>{
    source=replace(source,"    authority: OriginalBcfVersion,\n    phase:", "    authority: OriginalBcfVersion,\n    topic_guid: Option<[u8; 36]>,\n    guid: [u8; 36],\n    phase:");
    source=replace(source,"        let revision = owner.authority.revision;",`        let revision = owner.authority.revision;
        let topic_guid = owner.topic_guid;
        let guid = owner.previous.as_ref().and_then(|markup| markup.previous.as_ref())
            .ok_or_else(|| ValueError::invariant("BCF viewpoint GUID missing"))?.result;`);
    return replace(source,"Self { authority, phase: BcfViewpointPhase::Opening", "Self { authority, topic_guid, guid, phase: BcfViewpointPhase::Opening");
  });
  return section(body,"/// 🗜️ Holds the issued paged version","fn finish_document",source=>{
    source=replace(source,"/// 🗜️ Holds the issued paged version while one canonical ZIP entry emits to a one-byte receiver.\npub struct OriginalBcfVersionZip {",sourceOwner+"/// 🗜️ Owns one issued BCF member through canonical ZIP entry emission and retirement.\npub struct OriginalBcfZipEntry {");
    source=replace(source,"source: Option<OriginalBcfPagedVersion>", "source: BcfZipSource");
    source=replace(source,"ready: bool, closing: bool,","ready: bool, closing: bool, central_taken: bool,");
    source=replace(source,"impl OriginalBcfVersionZip {","impl OriginalBcfZipEntry {");
    const a=source.indexOf("    pub fn receive("),b=source.indexOf("    pub fn prepare(",a);
    if(a<0||b<=a)throw Error("Version ZIP receiver moved");
    source=source.slice(0,a)+receive+source.slice(b);
    source=source.replaceAll('.source.as_ref().ok_or_else(|| ValueError::invariant("BCF version source missing"))?.authority.check', '.source.authority().ok_or_else(|| ValueError::invariant("BCF ZIP source missing"))?.check');
    source=replace(source,"if !self.complete() || out.is_some() { return Err(ValueError::invariant(\"BCF ZIP central receiver is not ready\")", "if !self.complete() || self.central_taken || out.is_some() { return Err(ValueError::invariant(\"BCF ZIP central receiver is not ready\")");
    source=replace(source,"*out = Some(central); Ok(RetainedCloneStep::Complete(progress))", "*out = Some(central); self.central_taken = true; Ok(RetainedCloneStep::Complete(progress))");
    source=replace(source,'        use semio_framework_value::{ValueError, RetainedCloneProgress, RetainedCloneStep}; let Some(owner) = slot.as_mut() else { return Ok(true); }; owner.source.authority().ok_or_else(|| ValueError::invariant("BCF ZIP source missing"))?.check(graph, read, cx)?;','        use semio_framework_value::{ValueError, RetainedCloneProgress, RetainedCloneStep}; let Some(owner) = slot.as_mut() else { return Ok(true); };\n        if let Some(authority) = owner.source.authority() { authority.check(graph, read, cx)?; }');
    source=replace(source,'if owner.source.as_ref().expect("checked source").body.is_none()', 'if owner.source.body_slot().ok_or_else(|| ValueError::invariant("BCF ZIP body owner missing"))?.is_none()');
    source=replace(source,'owner.source.as_mut().expect("checked source").body = Some(body);','*owner.source.body_slot().expect("checked BCF body owner") = Some(body);');
    source=replace(source,"        if owner.source.is_some() { OriginalBcfPagedVersion::close_slot(&mut owner.source, graph, read, cx)?; return Ok(false); }",
      "        if owner.source.authority().is_some() { owner.source.close(graph, read, cx)?; return Ok(false); }");
    if(source.includes("OriginalBcfVersionZip")||source.includes("source.as_ref().expect"))throw Error("Old ZIP-specific receiver remains");
    return source;
  });
}
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string,string,string];
const inventory:Row[]=JSON.parse(verified(join(source,"inventory.json"),"0764d54e789bae4665a83fd7e0677a991ee37e6041a06d54f657b265a8af3dcd").toString());
const rows=inventory.filter(([p])=>p.includes("🏙️bim")&&(p.endsWith("/🏗️ifc/🦀️.rs")||p.endsWith("/📤️export-model/🧪️tests/🔬️unit/🦀️.rs")));
if(rows.length!==2)throw Error("Expected IFC and integration regression");
const outputs:[Row,string][]=[];
for(const [path,live,parent] of rows){
  verified(path,live);
  let body=verified(join(source,"tree",path),parent).toString();
  if(path.endsWith("/🏗️ifc/🦀️.rs"))body=sourcePatch(body);
  else {
    if(!body.includes("OriginalBcfVersionZip::receive("))throw Error("Missing version member regression");
    body=body.replaceAll("OriginalBcfVersionZip::receive(", "OriginalBcfZipEntry::receive_version(").replaceAll("OriginalBcfVersionZip","OriginalBcfZipEntry");
  }
  outputs.push([[path,live,parent,hash(body)],body]);
}
const pending=mkdtempSync(target+"-");
for(const [[p],body] of outputs){
  const out=join(pending,"tree",p);
  mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);
}
const manifest=JSON.stringify(outputs.map(([row])=>row))+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,target);
console.log(JSON.stringify({manifest:hash(manifest),files:outputs.length}));
