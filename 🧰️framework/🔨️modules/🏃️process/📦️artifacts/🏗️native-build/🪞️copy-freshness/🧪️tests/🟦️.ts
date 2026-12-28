/** 🪞️ Contract: a compiled unit counts as fresh only when its inputs have the same contents in the copy being built, shown with a real Cargo workspace built from two copies into one target.
 * @see ../🟦️.ts
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {cpSync,existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {CopyStaleErrorV1,decideStaleCopyUnitsV1,refreshCopyBuildDirectoryV1,requireCopyBuildFreshV1,type CopyUnitV1} from "../🟦️.ts";
import shared from "./🔣️.json";
import {hermeticRustV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";

test("every shared case",()=>{for(const row of shared.cases)for(const mode of ["refresh","check"] as const)expect(Object.fromEntries(decideStaleCopyUnitsV1(row.units as unknown as CopyUnitV1[],row.rootChanged,mode)),row.id+" "+mode).toEqual(row[mode] as never);});

test("the Python implementation agrees on every shared case",()=>{const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);expect(run.stdout.trim()).toBe("ok "+shared.cases.length);});

const files:Record<string,string>={
 "Cargo.toml":'[workspace]\nresolver="2"\nmembers=["library/packages/rust","program/packages/rust","steady/packages/rust"]\n',
 ".cargo/config.toml":'[build]\nrustc="rustc"\nrustc-wrapper=""\n'+"[unstable]\nchecksum-freshness = true\nbuild-dir-new-layout = true\n",
 "library/packages/rust/Cargo.toml":'[package]\nname="copy-library"\nversion="0.1.0"\nedition="2021"\nbuild="build.rs"\n[lib]\npath="../../lib.rs"\n',
 "library/packages/rust/build.rs":'fn main(){println!("cargo:rerun-if-changed=data.txt");println!("cargo:rustc-env=COPY_DATA={}",std::fs::read_to_string("data.txt").unwrap().trim());}\n',
 "library/packages/rust/data.txt":"d1\n",
 "library/lib.rs":'pub fn greet()->String{format!("one {}",env!("COPY_DATA"))}\n',
 "program/packages/rust/Cargo.toml":'[package]\nname="copy-program"\nversion="0.1.0"\nedition="2021"\n[[bin]]\nname="copy-program"\npath="../../main.rs"\n[dependencies]\ncopy-library={path="../../../library/packages/rust"}\ncopy-steady={path="../../../steady/packages/rust"}\n',
 "program/main.rs":'fn main(){println!("{} {}",copy_library::greet(),copy_steady::name())}\n',
 "steady/packages/rust/Cargo.toml":'[package]\nname="copy-steady"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="../../lib.rs"\n',
 "steady/lib.rs":'pub fn name()->&\'static str{"steady"}\n',
};

test("a second copy built into the same target ships its own contents: without the refresh Cargo keeps the old unit and the end check refuses it",()=>{
 const home=mkdtempSync(join(tmpdir(),"semio-copy-")),first=join(home,"c","first"),second=join(home,"c","second"),build=join(home,"build"),target=join(home,"target");
 const cargo=(root:string,...args:string[])=>{const rust=hermeticRustV1({CARGO_HOME:join(home,"cargo-home"),CARGO_BUILD_BUILD_DIR:build,CARGO_TARGET_DIR:target,RUSTC_WRAPPER:""}),run=spawnSync(rust.cargo,args,{cwd:root,encoding:"utf8",env:rust.environment});expect(run.status,run.stderr).toBe(0);return run.stderr;};
 const program=()=>spawnSync(join(target,"release",process.platform==="win32"?"copy-program.exe":"copy-program"),{encoding:"utf8"}).stdout.trim();
 try{
  for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(first,path)),{recursive:true});writeFileSync(join(first,path),text);}
  cargo(first,"generate-lockfile","--offline");
  refreshCopyBuildDirectoryV1({buildDirectory:build,sourceRoot:first},()=>{});
  cargo(first,"build","--release","--offline");
  requireCopyBuildFreshV1({buildDirectory:build,sourceRoot:first});
  expect(program()).toBe("one d1 steady");
  cpSync(first,second,{recursive:true,preserveTimestamps:true});
  writeFileSync(join(second,"library/lib.rs"),files["library/lib.rs"]!.replace("one","two"));
  cargo(second,"build","--release","--offline");
  expect(program(),"Cargo alone keeps the unit of the first copy").toBe("one d1 steady");
  expect(()=>requireCopyBuildFreshV1({buildDirectory:build,sourceRoot:second})).toThrow(CopyStaleErrorV1);
  const lines:string[]=[],removed=refreshCopyBuildDirectoryV1({buildDirectory:build,sourceRoot:second},line=>lines.push(line));
  expect(removed.map(row=>row.unit.split(" ")[0]),"the unchanged crate stays").not.toContain("copy-steady");
  expect(removed.some(row=>row.reason==="input-differs")).toBe(true);
  expect(removed.find(row=>row.unit.startsWith("copy-program "))?.reason,"a dependent follows").toBe("depends-on-stale");
  for(const word of ["Checking which","Prüfe","compiled again","neu übersetzt"])expect(lines.join("\n")).toContain(word);
  expect(lines[0]).toEndWith(": 0/"+lines[0]!.split("/").at(-1));
  const log=cargo(second,"build","--release","--offline");
  expect(log).toContain("copy-library");expect(log).not.toContain("copy-steady");
  expect(program()).toBe("two d1 steady");
  requireCopyBuildFreshV1({buildDirectory:build,sourceRoot:second});
  expect(existsSync(first)).toBe(true);
 }finally{rmSync(home,{recursive:true,force:true});}
},600_000);
