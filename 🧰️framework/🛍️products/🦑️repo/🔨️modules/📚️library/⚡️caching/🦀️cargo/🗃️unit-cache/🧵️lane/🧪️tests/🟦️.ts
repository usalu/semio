import {existsSync,mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {compilerTemporaryArgumentsV1,enterLaneV1,lanePathsV1} from "../🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import envelope from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/🧬️schema/🔣️.json" with {type:"json"};
const layout=UNIT_CACHE_POLICY_V1.layout,budget=envelope.definitions.Budget.const,policy=envelope.definitions.Policy.const;
const workspace=(()=>{let directory=dirname(fileURLToPath(import.meta.url));while(directory!==dirname(directory)&&!existsSync(join(directory,".cargo","config.toml")))directory=dirname(directory);return directory;})();
test("rustc gets the short lane temporary directory for compilations and nothing for probes",()=>{
 const root=mkdtempSync(join(tmpdir(),"lane-temporaries-"));
 try{
  const paths=lanePathsV1(root,"p000000"),compile=["--crate-name","a","--out-dir","o","-Z","threads=0"],args=compilerTemporaryArgumentsV1(paths.temporaries,compile);
  expect(compilerTemporaryArgumentsV1(join(root,"stable"),["--crate-name","a","--out-dir","o"])).toEqual([]);expect(compilerTemporaryArgumentsV1(join(root,"probe"),["--crate-name","___","--print=file-names","-Z","threads=0"])).toEqual([]);
  expect(args).toEqual(["-Z","temps-dir="+join(root,layout.lanes,"p000000",layout.compilerTemporaries)]);
  const plain=["--crate-name","a","--out-dir","o"],nightly=compilerTemporaryArgumentsV1(paths.temporaries,plain,{RUSTUP_TOOLCHAIN:"nightly-2026-07-20-aarch64-apple-darwin"});
  expect(nightly).toEqual(args);expect(compilerTemporaryArgumentsV1(paths.temporaries,plain,{RUSTC_BOOTSTRAP:"1"})).toEqual(args);expect(compilerTemporaryArgumentsV1(join(root,"stable"),plain,{RUSTUP_TOOLCHAIN:"stable"})).toEqual([]);
  expect(compilerTemporaryArgumentsV1(paths.temporaries,plain,{},["/home/u/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"])).toEqual(args);expect(compilerTemporaryArgumentsV1(join(root,"stable"),plain,{},["/home/u/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc"])).toEqual([]);
  expect(existsSync(paths.temporaries)).toBe(true);
  expect(compilerTemporaryArgumentsV1(join(root,"unused"),["-vV"])).toEqual([]);expect(existsSync(join(root,"unused"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("the layout the path envelope budgets for equals the layout the unit cache creates",()=>{
 expect(layout.compilerTemporaries).toBe(policy.temporaryDirectory);
 expect(budget.laneDirectory).toBe(layout.lanes);
 expect(UNIT_CACHE_POLICY_V1.pool.product.prefix.length+UNIT_CACHE_POLICY_V1.pool.product.digestDigits).toBe(budget.laneCharacters);
 expect(()=>lanePathsV1("/r","q"+"0".repeat(budget.laneCharacters-1))).not.toThrow();
 const inCheckout=budget.roots.filter(row=>row.laneRoot===null).map(row=>row.cacheDirectory),fallback=budget.roots.map(row=>row.fallbackCacheDirectory).filter(Boolean);
 expect([...new Set([...inCheckout,...fallback])].length).toBe(1);
 for(const row of budget.roots)expect(row.cacheDirectory.split("/").at(-1)).toBe("u");
 expect(readFileSync(join(workspace,".cargo","config.toml"),"utf8")).toContain("build-dir = \""+inCheckout[0]+"/"+budget.laneDirectory+"/");
});
test("a command releases its lane once, its marker goes and a second release changes nothing",()=>{
 const root=mkdtempSync(join(tmpdir(),"lane-release-"));
 try{
  const entered=enterLaneV1(root,"p000000"),before=existsSync(entered.paths.live)?readFileSync(join(entered.paths.metadata)).length:0;
  expect(before).toBeGreaterThan(0);
  entered.release();entered.release();
  expect(readdirSync(entered.paths.live)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
