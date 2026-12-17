import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
const source="\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f5a8}\uFE0Fraster/\u{1f5ff}\uFE0Fartifacts/\u{1f5a8}\uFE0Fraster/\u{1f3c5}\uFE0Fstandards/\u{1f516}\uFE0F1/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u270F\uFE0Feditor/\u{1f3ae}\uFE0Fcommands/\u{1f3af}\uFE0Fselect-pixels/\u{1f4e6}\uFE0Fcoverage/\u{1f980}\uFE0F.rs";
const original=readFileSync(source,"utf8"),hash=createHash("sha256").update(original).digest("hex");
if(hash!=="8d1836bc5ddd13a244e0d5ade1a72143f2b7573c3e67732f3abeee207952b4af")throw Error("span writer source changed; re-audit before staging");
const before=`        let maximum=(effect.remaining_work_units()? as usize).min(grant.maximum_copy_bytes/32).min(1024);
        let mut work=0;
        while self.cursor<self.total_pixels&&self.cursor<coverage.len()&&work<maximum&&continue_work()&&effect.performed(1)?{
            let alpha=coverage[self.cursor];work+=1;
            if let Some(span)=self.pending.as_mut(){if span.coverage==u32::from(alpha)&&span.start as usize+span.length as usize==self.cursor{span.length+=1;}else{self.complete_span=true;break;}}
            else if alpha!=0{self.pending=Some(RasterSelectionSpan{start:self.cursor as u32,length:1,coverage:u32::from(alpha)});}
            self.cursor+=1;
        }
        Ok((false,RetainedCloneProgress{copied_items:usize::from(work!=0),copied_bytes:work*32,..Default::default()}))`;
const after=`        let maximum=(effect.remaining_work_units()? as usize).min(1024);
        let(mut work,mut written)=(0usize,0usize);
        while self.cursor<self.total_pixels&&self.cursor<coverage.len()&&work<maximum{
            let alpha=coverage[self.cursor];
            let bytes=match self.pending.as_ref(){
                Some(span) if span.coverage==u32::from(alpha)&&span.start as usize+span.length as usize==self.cursor=>size_of::<u32>()+size_of::<usize>(),
                Some(_)=>size_of::<bool>(),
                None if alpha!=0=>size_of::<Option<RasterSelectionSpan>>()+size_of::<usize>(),
                None=>size_of::<usize>(),
            };
            if bytes>grant.maximum_copy_bytes.saturating_sub(written)||!continue_work()||!effect.performed(1)?{break;}
            work+=1;written+=bytes;
            if let Some(span)=self.pending.as_mut(){if span.coverage==u32::from(alpha)&&span.start as usize+span.length as usize==self.cursor{span.length+=1;}else{self.complete_span=true;break;}}
            else if alpha!=0{self.pending=Some(RasterSelectionSpan{start:self.cursor as u32,length:1,coverage:u32::from(alpha)});}
            self.cursor+=1;
        }
        Ok((false,RetainedCloneProgress{copied_items:usize::from(work!=0),copied_bytes:written,..Default::default()}))`;
if(original.split(before).length!==2)throw Error("writer source changed");const code=original.replace(before,after);
const rustfmt="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt",r=Bun.spawnSync([rustfmt,"--edition","2021","--emit","stdout"],{stdin:Buffer.from(code),stdout:"ignore",stderr:"pipe"});if(r.exitCode!==0)throw Error(r.stderr.toString());
writeFileSync(join(import.meta.dir,"wand-span-receipts.patch"),createTwoFilesPatch("a/"+source,"b/"+source,original,code));writeFileSync(join(import.meta.dir,"wand-span-receipts-source.json"),JSON.stringify({source,sha256:hash},null,2)+"\n");console.log("staged span receipts "+hash);
export {source,code,before,after};
