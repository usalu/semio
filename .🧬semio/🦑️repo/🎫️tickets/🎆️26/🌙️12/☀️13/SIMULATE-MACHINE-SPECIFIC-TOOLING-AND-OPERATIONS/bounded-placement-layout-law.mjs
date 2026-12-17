import assert from "node:assert/strict";
const [source,macro,generated]=process.argv.slice(2);
const rust=await Bun.file(source).text();
const mutation=await Bun.file(macro).text();
const root=rust.match(/pub struct PlacementHover \{\n[\s\S]+?\n\}/u)?.[0];
assert(root&&mutation.includes("Snapshot { transient: $state }"));
const compiler=process.env.SEMIO_PLACEMENT_RUSTC??Bun.which("rustc");
assert(compiler);
const definitions="pub struct PlacementFixtures([u8;16384]);\n"+root+"\npub enum PlacementHoverMutation { Snapshot { transient: PlacementHover } }\n";
const limits="const _: () = assert!(size_of::<PlacementHover>() <= 256 && size_of::<PlacementHoverMutation>() <= 256);\n";
const input="use std::mem::size_of;\n"+definitions+limits;
for(const target of ["native","wasm32-wasip2"]){
    const args=["--edition","2024","--crate-type","lib","--emit","metadata="+generated+"/placement-"+target+".rmeta","-"];
    if(target!=="native")args.splice(0,0,"--target",target);
    const result=Bun.spawnSync([compiler,...args],{stdin:Buffer.from(input),stdout:"pipe",stderr:"pipe"});
    assert.equal(result.exitCode,0,result.stderr.toString());
    console.log("The live placement root and single snapshot mutation fit 256 bytes on "+target+".");
}
