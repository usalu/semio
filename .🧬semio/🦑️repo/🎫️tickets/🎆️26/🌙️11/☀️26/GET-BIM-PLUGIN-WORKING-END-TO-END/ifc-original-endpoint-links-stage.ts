import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="qn",outStage="qq"]=process.argv.slice(2);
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
let j=current(joins), m=current(main);
const look="/// 🧮️ Accumulates one node member";
const insert=j.indexOf(look);
if(insert<0)throw Error("node reducer changed");
j=j.slice(0,insert)+`/// 🔀️ Selects the link from one node tip to another.
#[derive(Clone, Copy)]
pub(crate) struct NodeLinks<K> {
    own: (K, Tip),
    through: (K, Tip),
    own_butts: bool,
}

impl<K: Eq + Copy> NodeLinks<K> {
    pub(crate) fn kind(self, key: K, band: &Band, tip: Tip) -> Option<JoinKind> {
        if self.own_butts && self.own != self.through {
            return ((key, tip) == self.through).then_some(JoinKind::Butt);
        }
        if band.preference(tip) == Some(EndJoin::Butt) {
            (self.own == self.through).then_some(JoinKind::Through)
        } else {
            Some(JoinKind::Miter)
        }
    }
}

`+j.slice(insert);
const finish="    pub(crate) fn finish(&self, me: &Band, band: impl Fn(K) -> Option<Band>) -> Option<Trim> {";
j=once(j,finish,`    pub(crate) fn links(&self, own: &Band) -> NodeLinks<K> {
        let (_, wall, tip) = self.through;
        NodeLinks { own: self.own, through: (wall, tip), own_butts: own.preference(self.own.1) == Some(EndJoin::Butt) }
    }

`+finish);
const linkStart=j.indexOf("    let me = (id.to_string(), tip);",j.indexOf("fn plan_node("));
const to=j.indexOf("    Node { trim, links }\n}",linkStart);
if(linkStart<0||to<=linkStart)throw Error("warm links changed");
j=j.slice(0,linkStart)+`    let choices = trims.links(own);
    let links = members.iter().filter_map(|(other, end)| {
        choices.kind(other.as_str(), &bands[other], *end).map(|kind| (other, *end, kind))
    });
    let front = links.clone().filter(|(_, _, kind)| *kind != JoinKind::Through);
    let through = links.filter(|(_, _, kind)| *kind == JoinKind::Through);
    let links = front.chain(through).map(|(other, end, kind)| (other.clone(), end, kind)).collect();
`+j.slice(to);
const trimAt=m.indexOf("/// ✂️ Retains the selected wall");
const next=m.indexOf("/// 🧱️ The plan bands",trimAt);
if(trimAt<0||next<=trimAt)throw Error("trim outline changed");
let owned=m.slice(trimAt,next);
owned=`/// 🧭️ A join from one trimmed endpoint to the specified tip or face of a neighbouring wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OriginalEndpointLink {
    pub kind: JoinKind,
    pub point: Point2,
}

struct EndpointTrim {
    trim: joins::Trim,
    links: Option<joins::NodeLinks<usize>>,
}

impl semio_framework_value::retirement::RetireOwned for EndpointTrim {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

`+owned;
owned=once(owned,"InferenceValues<joins::Trim>","InferenceValues<EndpointTrim>");
owned=once(owned,"pending: Option<joins::Trim>","pending: Option<EndpointTrim>");
for(const row of [0,1]) owned=once(owned,`self.values.get(${row}).copied().ok_or_else`,`self.values.get(${row}).map(|end| end.trim).ok_or_else`);
owned=once(owned,"self.pending = match contact {","let trim = match contact {");
owned=once(owned,`                let result = self.node.as_ref().and_then(|node| node.finish(&own, band));
                Some(result.ok_or_else(|| ValueError::invariant("original wall trim ring band has retired"))?)
            }
        };
        Ok(false)`,`                let result = self.node.as_ref().and_then(|node| node.finish(&own, band));
                Some(result.ok_or_else(|| ValueError::invariant("original wall trim ring band has retired"))?)
            }
        };
        self.pending = trim.map(|trim| EndpointTrim { trim, links: self.node.as_ref().map(|node| node.links(&own)) });
        Ok(false)`);
owned=once(owned,"self.values.get(tip_index(tip)).copied()","self.values.get(tip_index(tip)).map(|end| end.trim)");
const planAt="    /// 📐️ Reads the four-vertex plan";
const planIndex=owned.indexOf(planAt);
if(planIndex<0)throw Error("plan reader changed");
owned=owned.slice(0,planIndex)+`    /// 🔗️ Reads one endpoint link by the original ordinal. An empty published slot means no link.
    pub fn endpoint_link(
        &self,
        bands: &OriginalWallBands,
        contacts: &OriginalWallContacts,
        read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>,
        tip: joins::Tip,
        other_wall: usize,
        other_end: JoinEnd,
    ) -> Option<Option<OriginalEndpointLink>> {
        self.get(read, tip)?;
        if bands.source != self.source || contacts.source != self.source || contacts.target != self.target {
            return None;
        }
        contacts.members.get(other_wall)?;
        let link = match contacts.contact(read, tip)? {
            OriginalTipContact::Butt { through, hit, .. } if other_wall == through && other_end == JoinEnd::Along => {
                Some(OriginalEndpointLink { kind: JoinKind::Butt, point: mark(hit) })
            }
            OriginalTipContact::Node if other_end != JoinEnd::Along => {
                let end = if other_end == JoinEnd::Start { joins::Tip::Start } else { joins::Tip::End };
                if !contacts.includes(read, tip, other_wall, end)? {
                    return Some(None);
                }
                let own = bands.get(read, self.target)??;
                let other = bands.get(read, other_wall)??;
                let choice = self.values.get(tip_index(tip))?.links?;
                choice.kind(other_wall, &other, end).map(|kind| OriginalEndpointLink { kind, point: mark(own.tip(tip)) })
            }
            _ => None,
        };
        Some(link)
    }

`+owned.slice(planIndex);
m=m.slice(0,trimAt)+owned+m.slice(next);
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("both issued wall trims publish"));
if(!testPath)throw Error("issued House test changed");
const tests=once(current(testPath),"                assert_ne!(warm.start.left, warm.end.left);",`                assert_ne!(warm.start.left, warm.end.left);
                let warm_link = warm.joins.iter().find(|join| join.end == JoinEnd::End && join.other == "w-ground-east" && join.other_end == JoinEnd::Start).expect("known House endpoint link");
                let issued_link = trims.endpoint_link(&bands, &contacts, &read, Tip::End, east, JoinEnd::Start).expect("published link row").expect("east endpoint is linked");
                assert_eq!((issued_link.kind, issued_link.point), (warm_link.kind, warm_link.point));
                assert_eq!(trims.endpoint_link(&bands, &contacts, &read, Tip::End, basement, JoinEnd::Start), Some(None));
                assert_eq!(trims.endpoint_link(&bands, &contacts, &read, Tip::End, snapshot.walls.len(), JoinEnd::Start), None);`);
const changed=new Map([[main,m],[joins,j],[testPath,tests]]);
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
