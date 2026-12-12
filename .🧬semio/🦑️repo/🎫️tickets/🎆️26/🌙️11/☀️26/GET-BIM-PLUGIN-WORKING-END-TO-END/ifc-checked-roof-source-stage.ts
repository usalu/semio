import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rd",outStage="rf"]=process.argv.slice(2);
if(!/^[a-z0-9]{2}$/.test(baseStage)||!/^[a-z0-9]{2}$/.test(outStage))throw Error("stage name changed");
const from=join(gen,baseStage), out=join(gen,outStage);
if(existsSync(out))throw Error("candidate already exists");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
type Row={path:string;pre:string;post:string};
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8"));
const patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("upstream patch changed");
const rows:Row[]=desc.files;
const before=new Map<string,Uint8Array>(rows.map(row=>{
 const data=readFileSync(resolve(root,row.path));
 if(sha(data)!==row.pre)throw Error("preimage changed: "+row.path);
 return [row.path,data];
}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const upstream=applyToolingPatchImagesV1(before,patch);
for(const row of rows)if(sha(upstream.get(row.path)!)!==row.post)throw Error("upstream image changed: "+row.path);
const layout="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/";
const main=layout+"🦀️.rs", joins=layout+"🔗️joins/🦀️.rs";
const current=(path:string)=>Buffer.from(upstream.get(path)!).toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
const roof=layout.replace("🧱️wall-layout/","🧊️element-solids/🏠️roofs/")+"🦀️.rs";
if(before.has(roof))throw Error("duplicate roof stage path");
const bytes=readFileSync(resolve(root,roof));
before.set(roof,bytes);
rows.push({path:roof,pre:sha(bytes),post:sha(bytes)});
let roofSource=bytes.toString("utf8");
const roofStart=roofSource.indexOf("fn plane_of(");
const roofEnd=roofSource.indexOf("//#endregion 🔖️Geometry",roofStart);
if(roofStart<0||roofEnd<=roofStart)throw Error("roof underside anchors changed");
roofSource=roofSource.slice(0,roofStart)+readFileSync(join(import.meta.dir,"ifc-checked-roof-source.rs.in"),"utf8")+roofSource.slice(roofEnd);
const attach=layout+"🧲️attach/🦀️.rs", attachTests=layout+"🧲️attach/🧪️tests/🔬️unit/🦀️.rs";
let source=current(attach);
const surfaceAt="pub fn surface_of(snapshot: &ModelSnapshot, id: &str, own: &StoreyLevel) -> AttachSurface {";
source=once(source,surfaceAt,surfaceAt+`
    match surface_of_checked(snapshot, id, own, &mut || Ok::<_, std::convert::Infallible>(())) {
        Ok(surface) => surface,
        Err(never) => match never {},
    }
}

/// 🛑️ Resolves the attachment surface without publishing a fallback if the caller interrupts roof generation.
pub fn surface_of_checked<E>(snapshot: &ModelSnapshot, id: &str, own: &StoreyLevel, checkpoint: &mut impl FnMut() -> Result<(), E>) -> Result<AttachSurface, E> {
    checkpoint()?;
`);
source=once(source,"        return AttachSurface { found: true, pieces: piece(&outline, &holes, top.raised(-thickness)).into_iter().collect(), thickness, reference: own.elevation + slab.offset - thickness };",`        let surface = AttachSurface { found: true, pieces: piece(&outline, &holes, top.raised(-thickness)).into_iter().collect(), thickness, reference: own.elevation + slab.offset - thickness };
        checkpoint()?;
        return Ok(surface);`);
source=once(source,"        return AttachSurface { found: true, pieces: piece(&outline, &holes, top.raised(-thickness)).into_iter().collect(), thickness, reference: own.top_elevation - ceiling.offset - thickness };",`        let surface = AttachSurface { found: true, pieces: piece(&outline, &holes, top.raised(-thickness)).into_iter().collect(), thickness, reference: own.top_elevation - ceiling.offset - thickness };
        checkpoint()?;
        return Ok(surface);`);
source=once(source,"::roofs::underside_pieces(roof, own);","::roofs::underside_pieces_checked(roof, own, checkpoint)?;");
source=once(source,"        return AttachSurface { found: true, pieces: pieces.into_iter().map(|(outline, under)| Piece { outline, holes: Vec::new(), under }).collect(), thickness: thicknesses.iter().sum(), reference: eave };",`        let mut attached = Vec::new();
        for (outline, under) in pieces {
            checkpoint()?;
            attached.push(Piece { outline, holes: Vec::new(), under });
        }
        return Ok(AttachSurface { found: true, pieces: attached, thickness: thicknesses.iter().sum(), reference: eave });`);
source=once(source,"    AttachSurface::default()\n}","    Ok(AttachSurface::default())\n}");
const tests=current(attachTests).trimEnd()+`

#[test]
fn checked_gable_attachment_never_returns_a_flat_fallback_on_interruption() {
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::attach::{surface_of, surface_of_checked};
    let snapshot = model(json!({}), json!({ "roofs": gable_roof() }));
    let own = StoreyLevel { top_elevation: 3.0, ..Default::default() };
    let expected = surface_of(&snapshot, "r", &own);
    assert_eq!(expected.pieces.len(), 2);
    let mut checkpoints = 0;
    let actual = surface_of_checked(&snapshot, "r", &own, &mut || { checkpoints += 1; Ok::<_, ()>(()) }).unwrap();
    assert_eq!(actual, expected);
    assert!(checkpoints > 6);
    for stop in 1..=checkpoints {
        let mut called = 0;
        let result = surface_of_checked(&snapshot, "r", &own, &mut || {
            called += 1;
            if called == stop { Err("stopped") } else { Ok(()) }
        });
        assert_eq!(result, Err("stopped"));
        assert_eq!(called, stop);
    }
}
`;
const changed=new Map([[roof,roofSource],[attach,source],[attachTests,tests]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,Buffer.from(before.get(path)!).toString("utf8"),data)).join("");
const verified=applyToolingPatchImagesV1(before,nextPatch);
const files=rows.map(row=>{
 const post=sha(verified.get(row.path)!);
 if(post!==(changed.has(row.path)?sha(changed.get(row.path)!):row.post))throw Error("unrelated image changed: "+row.path);
 return {...row,post};
});
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));
