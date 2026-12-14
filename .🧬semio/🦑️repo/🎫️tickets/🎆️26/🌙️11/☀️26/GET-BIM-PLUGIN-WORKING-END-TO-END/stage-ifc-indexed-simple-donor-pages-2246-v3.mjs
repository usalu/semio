import {readFileSync as r,writeFileSync as w,mkdirSync as mk} from "node:fs";
const t=import.meta.dir,g=t+"/🗑️generated/",inventory=r(g+"bim-build-2237/inventory.json"),sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
if(sha(inventory)!=="e701e1b4a8c029dd9d76bfdb5ac84a8287c25d417eebd75d629aa3bc34d4010c")throw Error("baseline inventory");
const [path,live,pre]=JSON.parse(inventory).find(([p])=>p.endsWith("🏗️ifc/🧰️writer/🦀️.rs"));
let source=r(g+"bim-build-2237/objects/"+pre,"utf8");if(sha(source)!==pre||pre!=="0676e5504f13362cbbcd765a0ed7458ee5df1feb918e78a4be1bd0b425953976")throw Error("writer predecessor");
function change(s,a,b){const at=s.indexOf(a);if(at<0||s.indexOf(a,at+1)>=0)throw Error(a);return s.slice(0,at)+b+s.slice(at+a.length);}
const five=["enumerated","door_enumerated","next_property","door_property","real_property"];
for(const family of five){
 for(const suffix of ["_donor","_retirement"]){
  const field=family+suffix,pattern=new RegExp("(?<![A-Za-z0-9_])"+field+": Option<(?:semio_framework_value::retirement::controlled::ControlledRetirement<)?OriginalIfcSimpleDonor>>?","g"),matches=[...source.matchAll(pattern)];
  if(matches.length!==1||!matches[0][0].includes("OriginalIfcSimpleDonor>"))throw Error(field);
  source=source.replace(pattern,x=>x.replace("OriginalIfcSimpleDonor>","OriginalIfcSimpleDonorPage>"));
 }
}
const cursor=source.indexOf("struct OriginalIfcPropertyCursor {");
const cursorEnd=source.indexOf("impl OriginalIfcPropertyCursor",cursor);
if(cursor<0||cursorEnd<=cursor)throw Error("indexed property custody");
source=source.slice(0,cursor)+change(source.slice(cursor,cursorEnd),"donor: Option<OriginalIfcSimpleDonor>","donor: Option<OriginalIfcSimpleDonorPage>")+source.slice(cursorEnd);
const recipes=[
 ["indexed_enumerated_property_step","issued IFC indexed enumerated property donor","OriginalIfcSimpleDonor::enumerated(enumeration)"],
 ["indexed_simple_property_step","issued IFC indexed property donor","if shape == OriginalIfcSimpleShape::Text { OriginalIfcSimpleDonor::for_text() } else { OriginalIfcSimpleDonor::new() }"],
 ["indexed_real_property_step","issued IFC indexed real property donor","OriginalIfcSimpleDonor::for_real()"],
];
for(const [id,message,constructor] of recipes){
 const begin=source.indexOf("    fn "+id+"<"),end=source.indexOf("\n    }",begin);
 if(begin<0||end<=begin)throw Error("indexed donor "+id);
 let fn=source.slice(begin,end);
 fn=change(fn,"donor: &mut Option<OriginalIfcSimpleDonor>","donor: &mut Option<OriginalIfcSimpleDonorPage>");
 const original=`        if donor.is_none() {
            if !cx.charge_retained_item(std::mem::size_of::<Option<OriginalIfcSimpleDonor>>(), 0, 0)? { return Ok(false); }
            *donor = Some(${constructor}); return Ok(false);
        }
        let donor = donor.as_mut().expect("${message}");`;
 fn=change(fn,original,`        let Some(donor) = paid_simple_donor_slot_step(donor, || ${constructor}, cx)? else { return Ok(false); };`);
 source=source.slice(0,begin)+fn+source.slice(end);
}
const before=source.lastIndexOf("#[derive",source.indexOf("struct OriginalIfcPropertyCursor {"));
if(before<0||!source.slice(before,source.indexOf("struct OriginalIfcPropertyCursor {")).includes("RetireOwned"))throw Error("cursor derive anchor");
const helper=`
type OriginalIfcSimpleDonorPage = semio_framework_value::PagedList<OriginalIfcSimpleDonor, 1>;

/// 📚️ Prepares one funded donor slot and lends only its stable, same-turn paid item.
fn paid_simple_donor_slot_step<'a>(
    slot: &'a mut Option<OriginalIfcSimpleDonorPage>,
    make_donor: impl FnOnce() -> OriginalIfcSimpleDonor,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<Option<&'a mut OriginalIfcSimpleDonor>, semio_os_kernel::InferenceWorkFailure> {
    use semio_framework_value::{PagedListReservationFailure, PagedListReservationOutcome, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, ValueError};
    if slot.is_none() {
        if !cx.charge_retained_item(std::mem::size_of::<Option<OriginalIfcSimpleDonorPage>>(), 0, 0)? { return Ok(None); }
        *slot = Some(OriginalIfcSimpleDonorPage::with_payload_page_bytes(4096).map_err(ValueError::from)?);
        return Ok(None);
    }
    let page = slot.as_mut().expect("paid indexed property donor page");
    if page.is_empty() {
        let grant = cx.retained_grant();
        if !page.has_reserved_slot() {
            let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
                let turn = page.reserve_one_funded(effect);
                match turn.result {
                    Ok(PagedListReservationOutcome::Denied) => Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())),
                    Ok(PagedListReservationOutcome::Ready(progress)) => Ok(RetainedCloneStep::Progress(progress)),
                    Err(PagedListReservationFailure::Work(error)) => Err(error),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                        let progress = RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                        Err(ValueError::from(error.refusal()).with_retained_progress(progress))
                    }
                }
            })? else { return Ok(None); };
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
            return Ok(None);
        }
        let mut donor = Some(make_donor());
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            page.push_reserved_effect(&mut donor, effect).result
        })? else { return Ok(None); };
        semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        return Ok(None);
    }
    if page.len() != 1 { return Err(ValueError::invariant("issued IFC indexed property donor extent changed").into()); }
    let quote = page.get_source_work_demand(0).map_err(ValueError::from)?;
    if !cx.charge_work_units(quote) { return Ok(None); }
    let value = page.get_mut_source_step(0, quote).result.map_err(ValueError::from)?
        .ok_or_else(|| ValueError::invariant("issued IFC indexed property loan denied"))?;
    Ok(Some(value))
}
`;
source=source.slice(0,before)+helper+"\n"+source.slice(before);
if(sha(r(path))!==live)throw Error("live writer moved");
const d=g+"ifc-paid-indexed-simple-donor-pages-2246-delta",post=sha(source);mk(d);mk(d+"/objects");w(d+"/objects/"+post,source,{flag:"wx"});
const manifest=JSON.stringify([[path,live,pre,post]])+"\n";w(d+"/updates.json",manifest,{flag:"wx"});console.log(JSON.stringify({manifest:sha(manifest),post}));
const verify=Bun.spawnSync([process.execPath,t+"/verify-bim-source-extension-native-staging.mjs","bim-canonical-2237.json","fb49eea87d8442d44bf0fa42ce818b81ab4e03acb83dc492abc92b56879eddba",JSON.stringify([["ifc-paid-indexed-simple-donor-pages-2246-delta",sha(manifest)]])],{stdout:"inherit",stderr:"inherit"});
process.exit(verify.exitCode??1);
