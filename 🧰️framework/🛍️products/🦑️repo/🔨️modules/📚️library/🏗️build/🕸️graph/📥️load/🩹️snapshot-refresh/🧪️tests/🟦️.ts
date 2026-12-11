import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {settleOwnerRegistryV1,withOwnerRegistryCustodyV1} from "../../🧭️registry-follow/🟦️.ts";
import {refreshSnapshotFromLiveV1,snapshotLackedFilesV1} from "../🟦️.ts";

const base=realpathSync(mkdtempSync(join(tmpdir(),"snapshot-refresh-")));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const crate="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎯️direct-work/📦️packages/🦀️rust";
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const registry=JSON.stringify({version:1,owners:[],catalogProviders:[]});
const lab=(name:string)=>{
  const root=join(base,name,"live"),sourceRoot=join(base,name,"snapshot");
  put(root,"📋️build-owners.json",registry);put(sourceRoot,"📋️build-owners.json",registry);
  return {root,sourceRoot};
};
const native=(roots:{sourceRoot:string})=>Object.assign(new Error(`Native dependency has no Cargo manifest: ${roots.sourceRoot}/${crate}/Cargo.toml (declared by ${roots.sourceRoot}/x/rust/Cargo.toml as path "../y")`),{code:"NATIVE_INPUT_ADMISSION"});

test("the classifier reads the file of every listed refusal, absolute in the snapshot or the live tree, or relative",()=>{
  const roots={root:"/w/live",sourceRoot:"/w/snap"};
  expect(snapshotLackedFilesV1(native(roots).message,roots)).toEqual([crate+"/Cargo.toml"]);
  expect(snapshotLackedFilesV1("Native dependency has no Cargo manifest: /w/live/a/Cargo.toml",roots)).toEqual(["a/Cargo.toml"]);
  expect(snapshotLackedFilesV1("Build owner manifest absent: g/rust/Cargo.toml (required by d)",roots)).toEqual(["g/rust/Cargo.toml"]);
  expect(snapshotLackedFilesV1('invalid build.graph.build-owner-manifest-absent-required-by-stale {"local":"g/rust/Cargo.toml","owner":"o"}',roots)).toEqual(["g/rust/Cargo.toml"]);
  expect(snapshotLackedFilesV1("Native dependency has no Cargo manifest: /elsewhere/Cargo.toml",roots)).toEqual([]);
  expect(snapshotLackedFilesV1("Native dependency has no Cargo manifest: ../../etc/Cargo.toml",roots)).toEqual([]);
  expect(snapshotLackedFilesV1("something else",roots)).toEqual([]);
});

test("a crate a peer added after the cut comes whole into the snapshot, never overwritten; a file the live tree lacks adds nothing",()=>{
  const l=lab("a");
  put(l.root,crate+"/Cargo.toml","[package]\nname=\"x\"\n");put(l.root,crate+"/🦀️.rs","fn main(){}\n");put(l.root,crate+"/target/junk","x");
  put(l.sourceRoot,crate+"/🦀️.rs","fn snapshot(){}\n");
  expect(refreshSnapshotFromLiveV1(l,[crate+"/Cargo.toml"])).toBe(1);
  expect(existsSync(join(l.sourceRoot,crate,"Cargo.toml"))).toBe(true);
  expect(existsSync(join(l.sourceRoot,crate,"target"))).toBe(false);
  expect(refreshSnapshotFromLiveV1(l,[crate+"/Cargo.toml"])).toBe(0);
  expect(refreshSnapshotFromLiveV1(l,["absent/Cargo.toml"])).toBe(0);
});

test("a read of a snapshot follows the refusal: the file is refreshed from the live tree and the attempt runs again with the carried work",async()=>{
  const l=lab("b");
  put(l.root,crate+"/Cargo.toml","[package]\nname=\"x\"\n");
  let calls=0,carried:unknown;const lines:string[]=[];
  const result=await settleOwnerRegistryV1(l.root,carry=>withOwnerRegistryCustodyV1<string>(new AbortController().signal,contain=>contain(async()=>{
    carried??=carry;expect(carry).toBe(carried);
    if(++calls===1)throw native(l);
    return existsSync(join(l.sourceRoot,crate,"Cargo.toml"))?"ok":"missing";
  })),{sourceRoot:l.sourceRoot,say:line=>lines.push(line)});
  expect(result).toBe("ok");
  expect(calls).toBe(2);
  expect(lines.join("")).toContain("snapshot-refreshed-from-live");
});

test("a file the live tree lacks too stays refused, not looped",async()=>{
  const l=lab("c");
  let calls=0;
  const error=await settleOwnerRegistryV1(l.root,()=>withOwnerRegistryCustodyV1<string>(new AbortController().signal,contain=>contain(async()=>{calls++;throw native(l);})),{sourceRoot:l.sourceRoot}).catch(value=>value);
  expect((error as Error).message).toContain("Native dependency has no Cargo manifest");
  expect(calls).toBe(1);
});
