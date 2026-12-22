import{expect,test}from"bun:test";
import{requireNxAuthorizerWorkerRolesDispatchedV1}from"../../🟦️.ts";

/** 🚪️ Contract: a capture refuses a declared worker role its command entry does not dispatch, in English and German, and passes when every role is dispatched or no entry is captured.
 * @see ../../🟦️.ts */
const ENTRY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📥️entry/🟦️.ts",text=(value:string)=>new TextEncoder().encode(value);
const role=text('export const WALK_FARM_CHILD_ROLE_V1="--semio-role=walk-farm-child";');
test("a dispatched role passes",()=>{expect(()=>requireNxAuthorizerWorkerRolesDispatchedV1(new Map([[ENTRY,text("args[0]===WALK_FARM_CHILD_ROLE_V1")],["a/🪆️captured/🟨️.mjs",role]]),{})).not.toThrow();});
test("an undispatched role is refused in both languages",()=>{expect(()=>requireNxAuthorizerWorkerRolesDispatchedV1(new Map([[ENTRY,text("args[0]===SLICE_WORKER_ROLE_V1")],["a/🪆️captured/🟨️.mjs",role]]),{})).toThrow(/--semio-role=walk-farm-child[\s\S]*Arbeiterrollen/u);});
test("a capture without the command entry passes",()=>{expect(()=>requireNxAuthorizerWorkerRolesDispatchedV1(new Map([["a/🪆️captured/🟨️.mjs",role]]),{})).not.toThrow();});

import { readFileSync } from "node:fs";
import { SqliteDatabaseV1 as Database } from "../../../../../../../../../../🔨️modules/⚙️runtime/🗃️sqlite/🟦️.ts";
import { closureEntrySitesV1, closureLiteralSitesV1 } from "../../🧭️sites/🟦️.ts";
import authored from "../../🧬️schema/🔣️.json";
import closureCases from "./entry-owners.json";
import { requireNxAuthorizerEntrySitesDeclaredV1 } from "../../🟦️.ts";

test("the sealed entry owners bind exactly the production sites", () => {
  const sources = new Map(closureCases.map(({ owner }) => [owner, readFileSync(new URL("../../../../../../../../../../../" + owner, import.meta.url))]));
  const db = new Database(":memory:");
  try {
    const declared = db.query("SELECT coalesce((SELECT json_extract(value, '$.count') FROM json_each(?) WHERE json_extract(value, '$.owner') = ?), 0) AS count");
    for (const { owner, computed, literals, modules } of closureCases) {
      const source = sources.get(owner)!.toString();
      const sites = closureEntrySitesV1(owner, source);
      const oracle = declared.get(JSON.stringify(authored.$defs.ComputedEntrySites.const), owner) as { count: number };
      expect(sites.filter(site => site.specifier === null).length).toBe(computed);
      expect(oracle.count).toBe(computed);
      for (const literal of literals) expect(sites.some(site => site.specifier === literal)).toBe(true);
      if (modules) {
        const imports = closureLiteralSitesV1(owner, source);
        for (const module of modules) expect(imports.some(site => site.specifier === module)).toBe(true);
      }
    }
    expect(() => requireNxAuthorizerEntrySitesDeclaredV1(sources, {})).not.toThrow();
    const [owner, bytes] = [...sources].find(([name]) => name.endsWith("/🛡️guard/🟦️.ts"))!;
    const extra = Buffer.from(bytes.toString() + "\nnew URL(unadmitted, import.meta.url);");
    expect(() => requireNxAuthorizerEntrySitesDeclaredV1(new Map([[owner, extra]]), {})).toThrow(/Computed entry site not declared/u);
  } finally { db.close(); }
});

/** 🛡️ The Warden's two computed child entries remain within their exact declared closure. */
test("the Warden entry declaration matches the live loop",()=>{
 const owner=closureCases.find(row=>row.owner.includes("🌡️host-capacity/🛡️warden/🔁️loop"))!,bytes=readFileSync(new URL("../../../../../../../../../../../"+owner.owner,import.meta.url)),sites=closureEntrySitesV1(owner.owner,bytes.toString()).filter(site=>site.specifier===null);
 expect(sites).toHaveLength(owner.computed);expect(sites.every(site=>site.text.includes("HOST_WARDEN_ENTRY_V1"))).toBe(true);
 expect(()=>requireNxAuthorizerEntrySitesDeclaredV1(new Map([[owner.owner,bytes]]),{})).not.toThrow();
 expect(()=>requireNxAuthorizerEntrySitesDeclaredV1(new Map([[owner.owner,Buffer.from(bytes.toString()+"\nnew URL(unadmitted, import.meta.url);")]]),{})).toThrow(/Computed entry site not declared/u);
});
