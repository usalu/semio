import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {renderCargoProfileConfigurationV1} from "../../🟦️.ts";

/** 🔗️ Contract: the Hub release is planned with the LTO setting its final link uses. Cargo plans every dependency from the profile (`thin` makes them bitcode-only, `-C linker-plugin-lto`), so a final link that runs without LTO hands that bitcode to the system linker; with `lto="off"` planned the dependencies carry object code and the final link works.
 * @see https://doc.rust-lang.org/cargo/reference/profiles.html#lto */
const env=Object.fromEntries(Object.entries(process.env).filter(([key])=>key==="CARGO_HOME"||!/^(CARGO_|RUSTC|RUSTFLAGS|SEMIO_)/u.test(key)));
const cargo=spawnSync("cargo",["-V"],{encoding:"utf8",env});
const build=(selectors:readonly string[])=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"hub-lto-link-")));
 try{
  for(const dir of ["dep/src","app/src"])mkdirSync(join(root,dir),{recursive:true});
  writeFileSync(join(root,"Cargo.toml"),'[workspace]\nmembers=["dep","app"]\nresolver="2"\n');
  writeFileSync(join(root,"dep/Cargo.toml"),'[package]\nname="dep"\nversion="0.1.0"\nedition="2021"\n');
  writeFileSync(join(root,"dep/src/lib.rs"),"pub fn a()->u32{41}\n");
  writeFileSync(join(root,"app/Cargo.toml"),'[package]\nname="app"\nversion="0.1.0"\nedition="2021"\n[dependencies]\ndep={path="../dep"}\n');
  writeFileSync(join(root,"app/src/main.rs"),'fn main(){println!("{}",dep::a()+1);}\n');
  const configs=["build.rustc=\"rustc\"","build.rustc-wrapper=\"\"","build.target-dir="+JSON.stringify(join(root,"target")),"build.build-dir="+JSON.stringify(join(root,"target"))].flatMap(row=>["--config",row]).concat(selectors.filter(row=>!row.includes(".package.")&&!row.includes("build-override")&&!row.startsWith("profile.release.trim-paths")).flatMap(row=>["--config",row]));
  const result=spawnSync("cargo",["build","--release","-v",...configs],{cwd:root,encoding:"utf8",env});
  const run=spawnSync(join(root,"target/release/app"),{encoding:"utf8"});
  return{status:result.status,stderr:result.stderr,plugin:/crate-name dep [^\n]*linker-plugin-lto/u.test(result.stderr),output:(run.stdout??"").trim()};
 }finally{rmSync(root,{recursive:true,force:true});}
};
test("the Hub owner plans lto off and a dependency plus final link built that way links and runs",()=>{
 const plan=renderCargoProfileConfigurationV1({version:1,mode:"release",target:"aarch64-apple-darwin",producer:"artifact",operation:"build"},"🌎️hub/Cargo.toml","repository");
 expect(plan.selectors).toContain('profile.release.lto="off"');
 if(cargo.status!==0)return;
 const built=build(plan.selectors);
 expect(built.status,built.stderr).toBe(0);
 expect(built.plugin).toBe(false);
 expect(built.output).toBe("42");
});
test("another native release workspace keeps thin LTO",()=>{
 const plan=renderCargoProfileConfigurationV1({version:1,mode:"release",target:"aarch64-apple-darwin",producer:"artifact",operation:"build"},"Cargo.toml","repository");
 expect(plan.selectors).toContain('profile.release.lto="thin"');
});
