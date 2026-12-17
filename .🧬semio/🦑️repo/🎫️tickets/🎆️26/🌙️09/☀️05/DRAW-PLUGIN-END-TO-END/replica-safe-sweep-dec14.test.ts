/** 🧪 Verifies displaced deletion does not change a symlink target or retry a refusal. */
import {expect, test} from "bun:test";
import {chmod,lstat,mkdir,mkdtemp,readdir,readlink,rm,symlink,unlink,writeFile} from "node:fs/promises";
import {join} from "node:path";

async function sweepWith(unlinkFn:typeof unlink=unlink) {
  const source=await Bun.file(process.env.SWEEP_SOURCE!).text();
  const match=source.match(/export async function sweepDisplaced\(directory:string\):Promise<void>\{[\s\S]*?\n\}/);
  if(!match)throw Error("missing captured sweep");
  const js=new Bun.Transpiler({loader:"ts"}).transformSync(match[0].replace("export ",""));
  return new Function("readdir","join","unlink","chmod","rm","displacedPrefix",js+";return sweepDisplaced")(readdir,join,unlinkFn,chmod,rm,"displaced-") as (dir:string)=>Promise<void>;
}

test("real displaced symlink and regular file unlink leave their targets and unrelated names unchanged",async()=>{
  const sandbox=await mkdtemp(join(import.meta.dir,"proof-"));
  try {
    const victim=join(sandbox,"victim"),staging=join(sandbox,"staging");
    await mkdir(victim);await chmod(victim,0o755);await mkdir(staging);
    await symlink(victim,join(staging,"displaced-link"),"dir");await writeFile(join(staging,"displaced-file"),"x");await writeFile(join(staging,"keep"),"y");
    const before=await lstat(victim,{bigint:true});expect(await readlink(join(staging,"displaced-link"))).toBe(victim);
    await (await sweepWith())(staging);
    const after=await lstat(victim,{bigint:true});expect(after.dev).toBe(before.dev);expect(after.ino).toBe(before.ino);expect(after.mode).toBe(before.mode);
    expect(await readdir(staging)).toEqual(["keep"]);
  } finally {await rm(sandbox,{recursive:true,force:true});}
});

test("a refused unlink is left for retry without chmod or a second deletion",async()=>{
  const sandbox=await mkdtemp(join(import.meta.dir,"refused-"));let calls=0;
  try {
    const file=join(sandbox,"displaced-file");await writeFile(file,"x");await chmod(file,0o444);const before=await lstat(file,{bigint:true});
    const refused=async (_path:string)=>{calls++;throw Object.assign(Error("readonly"),{code:"EPERM"});};
    await (await sweepWith(refused as typeof unlink))(sandbox);
    const after=await lstat(file,{bigint:true});expect(calls).toBe(1);expect(after.ino).toBe(before.ino);expect(after.mode).toBe(before.mode);
  } finally {await rm(sandbox,{recursive:true,force:true});}
});
