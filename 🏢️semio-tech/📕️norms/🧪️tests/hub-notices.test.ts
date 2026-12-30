import {execFileSync} from "node:child_process";
import {copyFileSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,it} from "vitest";
import {prepareNormsCargoNoticeMetadataV1,prepareNormsHubNoticeMetadataV1} from "../🔨️modules/⚖️licences/🦀️cargo/🟦️.ts";

it("keeps selected Norms package metadata usable when an unselected Hub member is absent",()=>{
  const root=mkdtempSync(join(tmpdir(),"norms-notices-"));
  const hub=join(root,"🌎️hub"), manifest=join(hub,"Cargo.toml");
  const environment={...process.env,CARGO_NET_OFFLINE:"true",RUSTUP_AUTO_INSTALL:"0",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:""};
  const cargo=(args:string[])=>execFileSync("cargo",args,{cwd:root,env:environment,encoding:"utf8",stdio:["ignore","pipe","pipe"]});
  try{
    copyFileSync(new URL("../../../rust-toolchain.toml",import.meta.url),join(root,"rust-toolchain.toml"));
    for(const name of ["norm-root","norm-dep","unselected"]){
      const crate=join(hub,name);
      mkdirSync(join(crate,"src"),{recursive:true});
      writeFileSync(join(crate,"src/lib.rs"),"");
      writeFileSync(join(crate,"Cargo.toml"),`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n${name==="norm-root"?'[dependencies]\nnorm-dep={path="../norm-dep"}\n':''}`);
    }
    writeFileSync(manifest,'[workspace]\nresolver="2"\nmembers=["norm-root","norm-dep","unselected"]\n');
    cargo(["generate-lockfile","--offline","--manifest-path",manifest]);
    rmSync(join(hub,"unselected"),{recursive:true});
    expect(()=>cargo(["metadata","--format-version","1","--locked","--offline","--manifest-path",manifest])).toThrow();
    const args=prepareNormsHubNoticeMetadataV1(root,["norm-root"],environment,join(root,".closure"),new AbortController().signal);
    const graph=JSON.parse(cargo(args));
    expect(graph.packages.map((entry:{name:string})=>entry.name).sort()).toEqual(["norm-dep","norm-root"]);
    expect(graph.resolve.nodes.some((node:{deps:{name:string}[]})=>node.deps.some(edge=>edge.name==="norm_dep"))).toBe(true);
  }finally{rmSync(root,{recursive:true,force:true});}
});


it("selects named roots in both the root and framework workspaces",()=>{
  const root=mkdtempSync(join(tmpdir(),"norms-other-notices-"));
  const environment={...process.env,CARGO_NET_OFFLINE:"true",RUSTUP_AUTO_INSTALL:"0",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:""};
  const cargo=(args:string[])=>execFileSync("cargo",args,{cwd:root,env:environment,encoding:"utf8",stdio:["ignore","pipe","pipe"]});
  try{
    copyFileSync(new URL("../../../rust-toolchain.toml",import.meta.url),join(root,"rust-toolchain.toml"));
    for(const [relative,prefix] of [["🧰️framework","framework"],["","graph"]] as const){
      const workspace=join(root,relative);for(const name of [prefix+"-root",prefix+"-dep",prefix+"-other"]){const crate=join(workspace,name);mkdirSync(join(crate,"src"),{recursive:true});writeFileSync(join(crate,"src/lib.rs"),"");writeFileSync(join(crate,"Cargo.toml"),`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n${name.endsWith("-root")?`[dependencies]\n${prefix}-dep={path="../${prefix}-dep"}\n`:""}`);}
      const manifest=join(workspace,"Cargo.toml");writeFileSync(manifest,`[workspace]\nresolver="2"\nmembers=["${prefix}-root","${prefix}-dep","${prefix}-other"]\n`);cargo(["generate-lockfile","--offline","--manifest-path",manifest]);rmSync(join(workspace,prefix+"-other"),{recursive:true});
      const args=prepareNormsCargoNoticeMetadataV1(root,relative,"wasm32-unknown-unknown",[prefix+"-root"],environment,join(root,".closure-"+prefix),new AbortController().signal);
      const graph=JSON.parse(cargo(args));expect(graph.packages.map((entry:{name:string})=>entry.name).sort()).toEqual([prefix+"-dep",prefix+"-root"]);expect(args).toContain("wasm32-unknown-unknown");
    }
  }finally{rmSync(root,{recursive:true,force:true});}
});
