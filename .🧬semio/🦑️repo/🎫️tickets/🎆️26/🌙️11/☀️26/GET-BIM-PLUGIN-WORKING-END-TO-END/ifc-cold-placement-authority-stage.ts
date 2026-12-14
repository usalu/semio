import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"tw"), out=join(gen,"tv"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qb changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qb postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs", writer=base+"🚪️io/📤️export/🏗️ifc/🧰️writer/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,100));return s.replace(a,b)};
let a=Buffer.from(images.get(editor)!).toString("utf8"),b=Buffer.from(images.get(ifc)!).toString("utf8"),c=Buffer.from(images.get(writer)!).toString("utf8");
a=once(a,`        if self.wall_emitted && !self.prepare_wall_turn(snapshot, cx)? {
            let stage = "bim-export-wall-placements"; cx.set_stage(stage);
            return Ok(ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW });
        }`,`        if self.wall_emitted {
            let fuel = cx.fuel_remaining();
            let retained = cx.retained_progress();
            if !self.prepare_wall_turn(snapshot, cx)? {
                let stage = "bim-export-wall-placements"; cx.set_stage(stage);
                return Ok(if fuel == cx.fuel_remaining() && retained == cx.retained_progress() { ArtifactCommandWorkStep::Pending { stage, preview: ENCODE_PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: ENCODE_PREVIEW } });
            }
        }`);
b=once(b,`            if wall_id != &opening.host || placement.is_none() { return Err(ValueError::invariant("issued IFC opening host placement changed").into()); }`,`            let staged = self.staged.as_ref().ok_or_else(|| ValueError::invariant("issued IFC writer retired"))?;
            let actual = staged.links.elements.get(wall_id).and_then(|id| staged.ifc.wall_placement(*id));
            if wall_id != &opening.host || actual.is_none() || placement != actual { return Err(ValueError::invariant("issued IFC opening host placement changed").into()); }`);
c=once(c,`impl Ifc {`,`impl Ifc {
    /// 🧱️ Reads the placement of an emitted wall product from the writer store.
    pub fn wall_placement(&self, product: u64) -> Option<u64> {
        let index = usize::try_from(product.checked_sub(1)?).ok()?;
        let instance = self.builder.as_ref()?.instances.get(index)?;
        if instance.id != product { return None; }
        let (kind, args) = instance.entities.as_slice().first()?;
        if kind != "IFCWALL" && kind != "IFCWALLSTANDARDCASE" { return None; }
        match args.get(5)? { V::Ref(id) => Some(*id), _ => None }
    }
`);
const modified=new Map([[editor,a],[ifc,b],[writer,c]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
