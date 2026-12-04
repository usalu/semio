import {expect,test} from "bun:test";
import {copyFileSync,mkdtempSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {sameBootstrapExecutableV1} from "../../📥️install/🟨️.mjs";
import {nativeRepoDigestV1} from "../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";

test("identical native seed bytes retain their inode and timestamp",()=>{
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifact)throw Error("Owned bootstrap fixture scratch directory required");
 const root=mkdtempSync(join(artifact,"seed-bytes-")),source=realpathSync(process.execPath),target=join(root,"repo"),foreign=join(root,"foreign");
 try{
  copyFileSync(source,target);writeFileSync(foreign,"foreign");
  const before=statSync(target),check=()=>{},digest=nativeRepoDigestV1(source,check,process.platform);
  expect(sameBootstrapExecutableV1(target,digest,check)).toBe(true);
  expect(sameBootstrapExecutableV1(foreign,digest,check)).toBe(false);
  expect(sameBootstrapExecutableV1(join(root,"missing"),digest,check)).toBe(false);
  const after=statSync(target);expect([after.ino,after.mtimeMs]).toEqual([before.ino,before.mtimeMs]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
