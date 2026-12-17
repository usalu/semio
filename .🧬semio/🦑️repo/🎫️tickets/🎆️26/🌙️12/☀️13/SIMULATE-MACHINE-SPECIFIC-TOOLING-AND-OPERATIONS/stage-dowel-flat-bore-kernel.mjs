import assert from "node:assert/strict";
const engine="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/",registry=engine+"🧠️native-registry/",files=[registry+"🏗️solid-transaction/🦀️.rs",registry+"🦀️.rs",engine+"📮️native-publication/🦀️.rs"],read=async p=>globalThis.dowelJigPrefix?.get(p)??await Bun.file(p).text(),before=await Promise.all(files.map(read));
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
const ctor=`/// 🕳️ Builds a private flat-bottom blind bore using its exact native boundary.
pub fn build_flat_bored_box(stock:SolidPrimitive,center:[f64;2],radius:f64,span:[f64;2])->Result<Body,ValueError>{
    let tool=SolidPrimitive::Cylinder{frame:Frame3{origin:Pnt3::new(center[0],center[1],span[0]),..Frame3::WORLD},radius,height:span[1]-span[0]};
    BoreBoundary::new(stock,tool).map(|shape|build_boundary_body(SolidBoundary::Bore(shape)))
}

`;
let low=once(before[0],"/// 🕳️ Builds a private through-bored box using its certified analytic boundary.",ctor+"/// 🕳️ Builds a private through-bored box using its certified analytic boundary.");
let exp=once(before[1],"pub use semio_framework_3d_brep_solid_transaction::{build_bored_box,","pub use semio_framework_3d_brep_solid_transaction::{build_flat_bored_box, build_bored_box,");
const method=`    /// 🕳️ Publishes one closed exact flat-bottom blind bore in certified Z-aligned box stock.
    pub fn flat_entry_bore_sync(&mut self,input:&GeometryHandle,entry:[f64;3],radius:f64,depth:f64,from_top:bool)->Result<GeometryHandle,BrepError>{
        let invalid=||BrepError::InvalidInput("flat bore requires a live aligned box, an interior profile and a retained blind web".into());
        let Some(stock @ SolidPrimitive::Box{origin,height,..})=self.native.live_translatable_box(input.as_str()) else{return Err(invalid())};
        let tol=Tol::DEFAULT.value();
        let bottom=origin.z;let top=bottom+height;let face=if from_top{top}else{bottom};
        if !entry.into_iter().chain([radius,depth]).all(f64::is_finite)||radius<=tol||depth<=tol||height-depth<=tol||(entry[2]-face).abs()>tol{return Err(invalid())}
        let span=if from_top{[top-depth,top]}else{[bottom,bottom+depth]};
        let body=semio_framework_3d_brep_native_registry::build_flat_bored_box(stock,[entry[0],entry[1]],radius,span).map_err(|error|BrepError::Operation(error.to_string()))?;
        let issues:Vec<_>=validate_body(&body).into_iter().filter(|issue|!issue.code.starts_with("warning-")).collect();
        if !issues.is_empty(){return Err(BrepError::Operation(format!("flat bore boundary failed validation: {issues:?}")))}
        self.native.merge_representation(body).into_iter().next().ok_or_else(||BrepError::Operation("flat bore publication has no solid".into()))
    }

`;
const xmethod=`    /// 🧭️ Publishes a signed X-face blind bore of a certified aligned box.
    pub fn flat_x_bore_sync(&mut self,input:&GeometryHandle,entry:[f64;3],radius:f64,depth:f64,from_max:bool)->Result<GeometryHandle,BrepError>{
        let invalid=||BrepError::InvalidInput("X blind bore requires the original certified box and its selected face".into());
        let Some(SolidPrimitive::Box{origin,width,depth:side,height})=self.native.live_translatable_box(input.as_str()) else{return Err(invalid())};
        let tol=Tol::DEFAULT.value();let face=origin.x+if from_max{width}else{0.0};
        if !entry.into_iter().chain([radius,depth]).all(f64::is_finite)||(entry[0]-face).abs()>tol{return Err(invalid())}
        let mut temporary=Vec::new();let result=(||{
            let local=self.box_prim_sync(side,height,width)?;temporary.push(local.clone());
            let center=[entry[1]-origin.y,entry[2]-origin.z,if from_max{width}else{0.0}];
            let cut=self.flat_entry_bore_sync(&local,center,radius,depth,from_max)?;temporary.push(cut.clone());
            let rotated=self.rotate_sync(&cut,[1.0,1.0,1.0],2.0*std::f64::consts::PI/3.0)?;temporary.push(rotated.clone());
            let placed=self.translate_sync(&rotated,[origin.x,origin.y,origin.z])?;
            if let Err(error)=self.validate_gate_sync(&placed){self.dispose_sync(&placed);return Err(BrepError::Operation(format!("transformed flat bore failed validation: {error:?}")))}
            Ok(placed)
        })();for handle in temporary.into_iter().rev(){self.dispose_sync(&handle);}result
    }

`;
let high=once(before[2],"    pub fn top_entry_bore_sync(",method+xmethod+"    pub fn top_entry_bore_sync(");
for(const [p,s] of [[files[0],low],[files[1],exp],[files[2],high]]){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(s),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
export const plannedEdits=files.map((p,i)=>[p,before[i],[low,exp,high][i]]);console.log("Native flat closed-bore API staged; semantic native gate unrun.");
