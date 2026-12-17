import assert from "node:assert/strict";
import {resolve} from "node:path";

export async function makePhysicalReplayLaw(prefix, options) {
    const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests";
    const suite=root+"/🔬️machine-replay/🦀️.rs";
    const path=root+"/🔬️unit/"+options.folder+"/🦀️.rs";
    const corpus=root+"/🧫️cases/"+options.fixture;
    const before=prefix?.get(suite)??await Bun.file(suite).text();
    const source=await Bun.file(import.meta.dir+"/"+options.law).text();
    const fixture=await Bun.file(import.meta.dir+"/"+options.fixture).text();
    assert(!prefix?.has(path)&&!await Bun.file(path).exists(),path);
    const exists=prefix?.get(corpus)??(await Bun.file(corpus).exists()?await Bun.file(corpus).text():null);
    if(exists!==null)assert.equal(exists,fixture,corpus);
    assert(!before.includes("mod "+options.module+";"),options.module);
    const after=before.trimEnd()+'\n#[path = "../🔬️unit/'+options.folder+'/🦀️.rs"]\nmod '+options.module+";\n";
    const edits=[[path,null,source],[suite,before,after]];
    if(exists===null)edits.push([corpus,null,fixture]);
    for(const [path,,value] of edits){
        assert(Buffer.byteLength(resolve(path))<=256,path);
        if(!path.endsWith(".rs"))continue;
        const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
            stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
        });
        assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
    }
    console.log("Exact BRep and retained-stock refusal law staged for "+options.module+".");
    return edits;
}
