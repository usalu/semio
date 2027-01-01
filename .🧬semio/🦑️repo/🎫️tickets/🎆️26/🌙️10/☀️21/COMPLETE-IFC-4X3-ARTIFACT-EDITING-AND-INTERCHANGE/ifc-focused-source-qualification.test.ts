/** 🧪 Confirms qualification hashes survive installation of the exact source postimages. */
import {expect,test} from "bun:test";
import {mkdtemp,rm} from "node:fs/promises";
import {join,resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";

test("qualification follows the exact overlay and records untouched dependencies",async()=>{
 const root=await mkdtemp(resolve(import.meta.dirname,"🗑️generated/ifc-registry-test-"));
 try{
  const program=join(root,"main.ts"),leaf=join(root,"leaf.ts"),created=join(root,"created.ts");
  const base='export {token} from "./leaf.ts";\n',next='export {token} from "./created.ts";\n';
  const updates=new Map([[leaf,next],[created,'export const token="qualified";\n']]);
  await Bun.write(program,base);
  await Bun.write(leaf,'export const token="preimage";\n');
  const {fingerprint}=createIfcFocusedQualification({
   release:"r400",program,candidate:resolve(import.meta.dirname,"🗑️generated/r400-auth"),
   pin:"607c43a1de252fb74bd0ec2bd0a2a5b6e581be7435f4e02c6f1142979d918ece",
   prior:"58d4d74845a832a8263f3fb1a973ddd52cc7f36166e0604d6d44d41bd264dae2",
   sourcePin:"a638f44e7f65535269657c76745956f300d68a321edae79e2f07e76aa41079aa",slices:[],
   readUpdates:async()=>updates,
  });
  const expected=await fingerprint();
  await Bun.write(created,updates.get(created)!);
  expect(await fingerprint()).toBe(expected);
  await Bun.write(leaf,updates.get(leaf)!);
  expect(await fingerprint()).toBe(expected);
  await Bun.write(program,base+"export const other=1;\n");
  expect(await fingerprint()).not.toBe(expected);
 }finally{await rm(root,{recursive:true,force:true});}
});
