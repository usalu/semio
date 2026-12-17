import {join} from "node:path";
const [ticket, writer, dir, rustc] = process.argv.slice(2);
const fragmentFile=writer.split("/🚪️io/")[0]+"/🚪️io/🧵️write/🦀️.rs";
const fragment=(await Bun.file(fragmentFile).text()).split("pub const PAGE:")[1].split("pub fn reserve<")[0];
for (const stage of ["before","after"]) {
 const path=stage==="before" ? writer : join(dir,"candidate-pdf-xref.rs");
 const s=(await Bun.file(path).text()).replaceAll("\r\n","\n");
 const shell=await Bun.file(join(ticket,"pdf-native-xref-kernel.rs.txt")).text();
 const helper=s.includes("fn xref_record_pending") ? s.slice(s.indexOf(" fn xref_record_pending"),s.indexOf(" fn reset_path")) : "";
 const begin=s.indexOf(" fn step(&mut self, storage:");
 const copy=s.slice(begin,s.indexOf("  if self.phase==0",begin));
 const final=s.split("\n").find(line=>line.startsWith("   51=>"));
 if (!fragment || !copy.includes("storage.copy(count)") || !final) throw Error("writer anchors drifted");
 const module=join(dir,stage+"-pdf-xref-kernel.rs"),bin=join(dir,stage+"-pdf-xref-kernel"),out=join(dir,stage+"-pdf-xref-records.bin");
 const step=copy+" let out=&mut self.pending;\n let objects=&self.owners.objects;\n match self.phase {\n"+final.replaceAll(")?;",").unwrap();")+"\n _=>{},\n }\n Ok(true)\n }\n";
 await Bun.write(module,"pub const PAGE:"+fragment+"\nconst XREF_RECORD_BYTES:usize=20;\n"+shell.replace("__PENDING__",helper).replace("__STEP__",step));
 for (const command of [[rustc,"--edition","2024","--crate-name","xref_kernel","-o",bin,module],[bin,out]]) {
  const result=Bun.spawnSync(command,{stdout:"inherit",stderr:"inherit"});
  if (result.exitCode!==0) throw Error(command[0]+" failed");
 }
}
