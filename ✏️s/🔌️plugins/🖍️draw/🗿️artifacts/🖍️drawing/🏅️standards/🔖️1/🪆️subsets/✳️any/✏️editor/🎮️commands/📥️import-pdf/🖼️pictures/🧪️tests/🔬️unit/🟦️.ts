/** 🧪️ The shared picture cases against SHA-256 of `node:crypto`. */
import {describe,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import law from "../../🧫️fixtures/🔣️.json";

const nameOf=(picture:{source:{data:string}})=>`image-asset-${createHash("sha256").update(Buffer.from(picture.source.data,"base64")).digest("hex")}-${law.seed}`;

describe("pictures of a PDF import",()=>{
  test("every distinct picture is added once across files",()=>{
    const added=new Set<string>();
    for(const picture of law.files.flat()){
      const name=nameOf(picture);
      expect(name).toBe((law.expect.keys as Record<string,string>)[picture.key]!);
      added.add(name);
    }
    expect([...added]).toEqual(law.expect.assets);
  });
});
