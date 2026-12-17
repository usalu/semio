import {join,dirname,resolve} from "node:path";
import {fileURLToPath} from "node:url";
const ticket=dirname(fileURLToPath(import.meta.url)),file=resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs");
let s=await Bun.file(file).text();
function once(a,b){if(s.split(a).length!==2)throw Error("PDF exact source anchor changed");s=s.replace(a,b)}
once(' fn reset_path(&mut self)', ' fn xref_owned_page(&self)->bool{self.xref_record_pending()&&self.destination==0&&self.owners.output.pages.last().is_some_and(|page|page.len()<PAGE)}\n fn reset_path(&mut self)');
once(`            let result = self.advance_step(&mut Storage::Original(work, effect)).map_err(DocumentSceneError::literal);
            work.note_source(true);
            SceneUnit { result: result.map(|()| self.progress()), cpu: 1, semantic: 0, stop: true }`,
`            let batching = self.xref_owned_page();
            if batching {
                let next=match self.next_demand(){Ok(next)=>next,Err(error)=>return SceneUnit{result:Err(DocumentSceneError::Refused(error)),cpu:0,semantic:0,stop:true}};
                if !work.admits_absolute(next){work.require_absolute(next);return SceneUnit{result:Ok(self.progress()),cpu:0,semantic:0,stop:true};}
            }
            let result = self.advance_step(&mut Storage::Original(work, effect)).map_err(DocumentSceneError::literal);
            work.note_source(true);
            let stop=!batching||!self.xref_owned_page()||self.work>=self.limits.max_work;
            SceneUnit { result: result.map(|()| self.progress()), cpu: 1, semantic: 0, stop }
`);
await Bun.write(join(ticket,"🗑️generated/candidate-pdf-xref-batch.rs"),s);
console.log("Prepared guarded ticket-only PDF xref batch");
