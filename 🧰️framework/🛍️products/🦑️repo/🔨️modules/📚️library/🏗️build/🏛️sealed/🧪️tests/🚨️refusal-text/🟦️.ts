/** 🚨️ Contract: a refusal that reaches the person at the terminal through the sealed start renders from its catalog in the selected languages, never as the machine line `code key {values}`.
 * @see ../../🟦️.ts sealedErrorTextV1 */
import{expect,test}from"bun:test";
import{sealedErrorTextV1}from"../../🟦️.ts";
import{refuseBuildV1}from"../../../📖️texts/🟦️.ts";
import catalog from"../../../📖️texts/🔣️.json"with{type:"json"};

const row=catalog.messages["sealed.no-usable-partition-group-named" as keyof typeof catalog.messages] as {en:string;de:string};

test("a sealed refusal renders from its catalog in the selected languages and names the unusable members",()=>{
 const values={door:"entry/door",examined:"2",members:"trees-incoherent kernel (shared); snapshot-missing runtime"},fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key as keyof typeof values]);
 const error=refuseBuildV1("failed","sealed.no-usable-partition-group-named",values);
 expect(sealedErrorTextV1(error,["en"])).toBe(fill(row.en));
 expect(sealedErrorTextV1(error,["de"])).toBe(fill(row.de));
 expect(sealedErrorTextV1(error,["en"])).toContain("trees-incoherent kernel (shared)");
 expect(sealedErrorTextV1(error,["en","de"])).toBe(fill(row.en)+"\n"+fill(row.de));
 expect(sealedErrorTextV1(error,["en","de"])).not.toContain("build.sealed");
});

test("any other failure keeps its own message",()=>{
 expect(sealedErrorTextV1(new Error("plain failure"),["en","de"])).toBe("plain failure");
 expect(sealedErrorTextV1("text",["en"])).toBe("text");
});
