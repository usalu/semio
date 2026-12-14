import {readFileSync as r,writeFileSync as w,mkdirSync as mk} from "node:fs";
const t=import.meta.dir,g=t+"/🗑️generated/",sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex"),b=g+"ifc-paid-indexed-simple-donor-pages-2246-delta/";
const inv=r(b+"updates.json");if(sha(inv)!=="f9caab784fab7971645c52fe07f3c3863ffd33b2d7745a157733402adac23a23")throw Error("indexed page baseline");
const [[path,live,,pre]]=JSON.parse(inv);let src=r(b+"objects/"+pre,"utf8");if(sha(src)!==pre)throw Error("indexed writer");
function edit(s,a,b){const at=s.indexOf(a);if(at<0||s.indexOf(a,at+1)>=0)throw Error(a);return s.slice(0,at)+b+s.slice(at+a.length);}
for(const family of ["property_set","next_set","door_set","property"]){
 for(const suffix of ["_donor","_retirement"]){
  const field=family+suffix,pattern=new RegExp("(?<![A-Za-z0-9_])"+field+": Option<(?:semio_framework_value::retirement::controlled::ControlledRetirement<)?OriginalIfcSimpleDonor>>?","g"),matches=[...src.matchAll(pattern)];
  if(matches.length!==1)throw Error(field);
  src=src.replace(pattern,x=>x.replace("OriginalIfcSimpleDonor>","OriginalIfcSimpleDonorPage>"));
 }
}
const at=src.indexOf("struct OriginalIfcSetCursor {"),end=src.indexOf("impl OriginalIfcSetCursor",at);
if(at<0||end<=at)throw Error("SetCursor source");
src=src.slice(0,at)+edit(src.slice(at,end),"donor: Option<OriginalIfcSimpleDonor>","donor: Option<OriginalIfcSimpleDonorPage>")+src.slice(end);
const start=src.indexOf("    fn indexed_property_set_step<"),finish=src.indexOf("\n    }",start);
if(start<0||finish<=start)throw Error("set producer missing");
let proc=src.slice(start,finish);
proc=edit(proc,"donor: &mut Option<OriginalIfcSimpleDonor>","donor: &mut Option<OriginalIfcSimpleDonorPage>");
proc=edit(proc,`        if donor.is_none() {
            if !cx.charge_retained_item(std::mem::size_of::<Option<OriginalIfcSimpleDonor>>(), 0, 0)? { return Ok(false); }
            *donor = Some(OriginalIfcSimpleDonor::for_set(ids, shape)); return Ok(false);
        }
        let donor = donor.as_mut().expect("issued IFC indexed property set donor");`,`        let Some(donor) = paid_simple_donor_slot_step(donor, || OriginalIfcSimpleDonor::for_set(ids, shape), cx)? else { return Ok(false); };`);
src=src.slice(0,start)+proc+src.slice(finish);
src=edit(src,`        if self.property_donor.is_none() {
            if !cx.charge_retained_item(std::mem::size_of::<Option<OriginalIfcSimpleDonor>>(), 0, 0)? { return Ok(false); }
            self.property_donor = Some(OriginalIfcSimpleDonor::new()); return Ok(false);
        }
        let donor = self.property_donor.as_mut().expect("issued IFC property donor");`,`        let Some(donor) = paid_simple_donor_slot_step(&mut self.property_donor, OriginalIfcSimpleDonor::new, cx)? else { return Ok(false); };`);
const original=src.split("pub struct OriginalIfcWriterStart {")[1].split("\n}")[0];
if(original.includes("Option<OriginalIfcSimpleDonor>")||/ControlledRetirement<OriginalIfcSimpleDonor>/.test(original))throw Error("inline simple writer donor left");
if(sha(r(path))!==live)throw Error("live writer moved");
const name="ifc-paid-set-and-first-simple-donor-pages-2246-delta",d=g+name,post=sha(src);mk(d);mk(d+"/objects");
w(d+"/objects/"+post,src,{flag:"wx"});const manifest=JSON.stringify([[path,live,pre,post]])+"\n";w(d+"/updates.json",manifest,{flag:"wx"});console.log(JSON.stringify({manifest:sha(manifest),post}));
const verify=Bun.spawnSync([process.execPath,t+"/verify-bim-source-extension-native-staging.mjs","bim-canonical-2237.json","fb49eea87d8442d44bf0fa42ce818b81ab4e03acb83dc492abc92b56879eddba",JSON.stringify([["ifc-paid-indexed-simple-donor-pages-2246-delta",sha(inv)],[name,sha(manifest)]])],{stdout:"inherit",stderr:"inherit"});
process.exit(verify.exitCode??1);
