import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧬️schema/🔣️.json" with {type:"json"};
import {COMPILER_IMAGE_CUSTODY_RECORD_V1,recordCompilerImageCustodyV1} from "../🏷️custody.ts";

test("the compiler custody record is the record declared by the native cleanup schema",()=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"custody-declared-"));
 try{
  expect(COMPILER_IMAGE_CUSTODY_RECORD_V1).toBe(schema.definitions.ImageCustodyRecordProtocol.const.filename);
  expect(recordCompilerImageCustodyV1(root)).toBe(true);
  const bytes=readFileSync(join(root,COMPILER_IMAGE_CUSTODY_RECORD_V1));
  expect(bytes.length).toBeLessThanOrEqual(schema.definitions.ImageCustodyRecordProtocol.const.maximumBytes);
  expect(validateJsonSchemaSubset(schema.definitions.ImageCustodyRecord,JSON.parse(bytes.toString()),schema)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
