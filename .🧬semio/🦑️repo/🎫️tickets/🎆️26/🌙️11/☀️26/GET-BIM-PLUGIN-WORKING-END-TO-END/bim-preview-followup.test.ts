import { expect,test } from "bun:test";
import Ajv from "ajv";
import schema from "./bim-preview-followup.schema.json";
import { packedPreviewRoot,parseBimSourceFollowupV1 } from "./bim-preview-followup.ts";
import vectors from "./bim-preview-followup.vectors.json";

test("the matched packed follow-up requires exact unique contained paths and valid digests",()=>{
  const validate=new Ajv({strict:false}).compile(schema);
  for(const vector of vectors) {
    const root="export" in vector?vector.export:"caller" in vector?packedPreviewRoot.slice(0,packedPreviewRoot.indexOf("/📦️distribution/")):packedPreviewRoot;
    const row={path:root+"/"+vector.path,before:vector.before,after:vector.after};
    const input={schema:"export" in vector?"semio.bim.raw-export-followup/v1":"semio.bim.packed-preview-followup/v1",changes:vector.repeat?[row,row]:[row]};
    expect(validate(input)).toBe(vector.schema);
    if(vector.accepted)expect(parseBimSourceFollowupV1(input).changes).toEqual([row]);else expect(()=>parseBimSourceFollowupV1(input)).toThrow();
  }
});


test("compiler capture is restricted to its four reviewed native paths",()=>{
  const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages";
  const paths=["📜️script.ts","📸️compiler-proof.ts","🧾️bim-evidence/🟦️.ts","🧾️bim-evidence/🧬️schema/🔣️.json"];
  const changes=paths.map(path=>({path:root+"/"+path,before:null,after:"a".repeat(64)}));
  const review={schema:"semio.bim.compiler-capture-followup/v1",changes};
  const validate=new Ajv({strict:false}).compile(schema);
  expect(validate(review)).toBe(true);
  expect(parseBimSourceFollowupV1(review)).toMatchObject({id:"compiler",changes});
  const unrelated={...review,changes:[...changes,{path:root+"/🔣️.json",before:null,after:"a".repeat(64)}]};
  expect(()=>parseBimSourceFollowupV1(unrelated)).toThrow();
  expect(()=>parseBimSourceFollowupV1({...review,changes:changes.slice(0,3)})).toThrow();
});
