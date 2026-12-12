/** 🚨️ Contract: a refusal that reaches the person at the terminal through the sealed start renders from its catalog in the selected languages, never as the machine line `code key {values}`.
 * @see ../../🟦️.ts sealedErrorTextV1 */
import{expect,test}from"bun:test";
import{sealedErrorTextV1}from"../../🟦️.ts";
import{refuseBuildV1}from"../../../📖️texts/🟦️.ts";
import catalog from"../../../📖️texts/🔣️.json"with{type:"json"};

const row=catalog.messages["sealed.no-coherent-authenticated-partition-group-is-available" as keyof typeof catalog.messages] as {en:string;de:string};

test("a sealed refusal renders from its catalog in the selected languages",()=>{
 const error=refuseBuildV1("failed","sealed.no-coherent-authenticated-partition-group-is-available");
 expect(error.message).toBe("failed build.sealed.no-coherent-authenticated-partition-group-is-available {}");
 expect(sealedErrorTextV1(error,["en"])).toBe(row.en);
 expect(sealedErrorTextV1(error,["de"])).toBe(row.de);
 expect(sealedErrorTextV1(error,["en","de"])).toBe(row.en+"\n"+row.de);
 expect(sealedErrorTextV1(error,["en","de"])).not.toContain("build.sealed");
});

test("any other failure keeps its own message",()=>{
 expect(sealedErrorTextV1(new Error("plain failure"),["en","de"])).toBe("plain failure\nplain failure");
 expect(sealedErrorTextV1("text",["en"])).toBe("text");
});
