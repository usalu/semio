import {mkdirSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

/** 🧰️ Writes the two-workspace corpus of the workspace lease tests: the repository workspace with one member and a nested workspace with one member. */
export function writeLeaseCorpusV1(root:string):void{
 const put=(path:string,body:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),body);};
 put("Cargo.toml",'[workspace]\nresolver="2"\nmembers=["kernel"]\n[workspace.package]\nedition="2021"\n');
 put("kernel/Cargo.toml",'[package]\nname="lease-kernel"\nversion="0.1.0"\nedition.workspace=true\n[lib]\npath="🦀️.rs"\n');put("kernel/🦀️.rs","pub fn kernel() {}\n");
 put("plugin/Cargo.toml",'[workspace]\nresolver="2"\nmembers=["crate"]\n');
 put("plugin/crate/Cargo.toml",'[package]\nname="lease-plugin"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="🦀️.rs"\n');put("plugin/crate/🦀️.rs","pub fn plugin() {}\n");
}
