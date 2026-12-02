import { strict as assert } from "node:assert";
import { constants, copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const fixture=JSON.parse(readFileSync("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📋️linked-copy/🧪️tests/🔣️.json","utf8"));
const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR,"node-copy-")),source=join(root,"source"),target=join(root,"target");
try {
 const original=Buffer.from(fixture.sourceHex,"hex"),existing=Buffer.from(fixture.existingHex,"hex");
 writeFileSync(source,original);
 copyFileSync(source,target,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);
 assert.deepEqual(readFileSync(target),original);
 writeFileSync(source,Buffer.from(fixture.replacementHex,"hex"));
 assert.deepEqual(readFileSync(target),original);
 writeFileSync(target,existing);
 assert.throws(()=>copyFileSync(source,target,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL),{code:"EEXIST"});
 assert.deepEqual(readFileSync(target),existing);
 console.log("Node copy oracle passed: bytes, independent mutation, EEXIST");
} finally {rmSync(root,{recursive:true,force:true});}
