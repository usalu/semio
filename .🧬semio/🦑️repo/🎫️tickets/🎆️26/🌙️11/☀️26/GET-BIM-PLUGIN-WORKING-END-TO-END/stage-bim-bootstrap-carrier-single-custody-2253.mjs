import {readFileSync as r,writeFileSync as w,mkdirSync as mk} from "node:fs";
const t=import.meta.dir,g=t+"/🗑️generated/",inventory=r(g+"bim-build-2249/inventory.json"),sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
if(sha(inventory)!=="596817828f1195966ff07b4c93a1b50f910bc31d858479e0fd115a8f1ff582f1")throw Error("baseline inventory");
const [path,live,pre]=JSON.parse(inventory).find(([p])=>p.endsWith("🏗️ifc/🦀️.rs")&&!p.includes("🗄️stdio"));
let src=r(g+"bim-build-2249/objects/"+pre,"utf8");if(sha(src)!==pre||pre!=="232f0037456615636e57059ea06489001abf416cbbb260f35880bd960f2994e5")throw Error("carrier predecessor");
function change(s,a,b){const at=s.indexOf(a);if(at<0||s.indexOf(a,at+1)>=0)throw Error(a);return s.slice(0,at)+b+s.slice(at+a.length);}
const writer="semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::OriginalIfcWriterStart";
const admission=src.indexOf('    pub fn admit(read: &IfcSnapshotRead, bootstrap: &mut Option<'+writer+'>');
const ready=src.indexOf("    /// 🔒️ Confirms the same source",admission);
if(admission<0||ready<=admission)throw Error("carrier admission");
let part=src.slice(admission,ready);
const construction=part.match(/^        Ok\(Some\((Self \{ source, operation: cx\.operation\(\)\.0, generation: cx\.generation\(\)\.0, parent,[^\n]+bootstrap: bootstrap\.take\(\) \})\)\)$/m);
if(!construction)throw Error("carrier initializer");
part=change(part,construction[0],`        Ok(Some(Self::with_bootstrap(source, cx.operation().0, cx.generation().0, parent, bootstrap.take())))
    }

    fn begin_bootstrap(read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_os_kernel::InferenceWorkFailure> {
        let source = Self::binding(read)?;
        let parent = cx.original_source_parent()?.source_identity()?;
        if !cx.charge_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self::with_bootstrap(source, cx.operation().0, cx.generation().0, parent, None)))
    }

    fn with_bootstrap(source: IfcSourceBinding, operation: u64, generation: u64, parent: usize, bootstrap: Option<${writer}>) -> Self {
        ${construction[1].replace("operation: cx.operation().0, generation: cx.generation().0","operation, generation").replace("bootstrap: bootstrap.take()","bootstrap")}`);
src=src.slice(0,admission)+part+src.slice(ready);
const start=src.indexOf("pub struct OriginalIfcColdBootstrap {"),end=src.indexOf("\nimpl StagedExport {",start);
if(start<0||end<=start)throw Error("cold bootstrap scope");
let cold=src.slice(start,end);
cold=change(cold,`    writer: Option<${writer}>,\n`,"");
cold=change(cold,"advance_funded: false, writer: None, carrier: None","advance_funded: false, carrier: None");
cold=change(cold,`        if self.phase == 0 {
            if self.writer.is_none() { self.writer = ${writer}::new(self.schema, cx)?; return Ok(None); }
        }
        if self.phase == 9 { return Err(ValueError::invariant("issued IFC bootstrap already transferred").into()); }`,`        if self.phase == 9 { return Err(ValueError::invariant("issued IFC bootstrap already transferred").into()); }
        if self.carrier.is_none() {
            if self.phase != 0 { return Err(ValueError::invariant("issued IFC bootstrap carrier missing").into()); }
            self.carrier = OriginalIfcExportCarrier::begin_bootstrap(read, cx)?;
            return Ok(None);
        }
        if self.phase == 0 {
            let carrier = self.carrier.as_mut().expect("issued IFC bootstrap carrier");
            if carrier.bootstrap.is_none() { carrier.bootstrap = ${writer}::new(self.schema, cx)?; return Ok(None); }
        }`);
const first=cold.indexOf("        let done = match self.phase {"),last=cold.indexOf("\n        if done",first);
if(first<0||last<=first)throw Error("cold bootstrap phase table");
const phases=cold.slice(first,last),cases=phases.split("\n").slice(1,8);
if(!cases.every(x=>x.includes('self.writer.as_mut().expect("bootstrap writer")'))||!phases.includes("7 => { self.carrier = OriginalIfcExportCarrier::admit"))throw Error("cold bootstrap phase table changed");
cold=cold.slice(0,first)+`        let carrier = self.carrier.as_mut().ok_or_else(|| ValueError::invariant("issued IFC bootstrap carrier missing"))?;
        let done = if self.phase == 7 {
            carrier.ready(read, cx)?
        } else {
            let writer = carrier.bootstrap.as_mut().ok_or_else(|| ValueError::invariant("issued IFC bootstrap writer missing"))?;
            match self.phase {
${cases.map(x=>"    "+x.replace('self.writer.as_mut().expect("bootstrap writer")',"writer")).join("\n")}
                _ => return Err(ValueError::invariant("issued IFC bootstrap phase changed").into()),
            }
        };`+cold.slice(last);
cold=change(cold,"        if let Some(writer) = self.writer.as_ref() { return writer.selected_close_demand(bytes); }\n","");
cold=change(cold,`        if owner.writer.is_some() { ${writer}::close_slot(&mut owner.writer, cx)?; return Ok(false); }\n`,"");
if(cold.includes("self.writer")||cold.includes("owner.writer"))throw Error("duplicate writer custody remains");
src=src.slice(0,start)+cold+src.slice(end);
if(sha(r(path))!==live)throw Error("live carrier moved");
const name="bim-bootstrap-carrier-single-custody-2253-delta",d=g+name,post=sha(src);mk(d);mk(d+"/objects");w(d+"/objects/"+post,src,{flag:"wx"});
const manifest=JSON.stringify([[path,live,pre,post]])+"\n";w(d+"/updates.json",manifest,{flag:"wx"});console.log(JSON.stringify({manifest:sha(manifest),post}));
const verify=Bun.spawnSync([process.execPath,t+"/verify-bim-source-extension-native-staging.mjs","bim-canonical-2249.json","4b09d5076b7036bbd917b457609b271d32c62ae9c9e724a72d33f5cbb6c4f4f2",JSON.stringify([[name,sha(manifest)]])],{stdout:"inherit",stderr:"inherit"});
process.exit(verify.exitCode??1);
