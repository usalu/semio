/** 🧩 Tests the complete staged image patch against its original source. */
import { test, expect } from "bun:test";
import { readFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { applyPatch, parsePatch } from "diff";
const ticket=dirname(import.meta.path);
const patch=readFileSync(join(ticket,"image-original-complete-candidate.patch"),"utf8");
test("all original-image owners compose on current files",()=>{
 const entries=parsePatch(patch);expect(entries.length).toBe(19);const names=entries.map(e=>e.newFileName!);
 expect(names.some(n=>n.endsWith("🎞️original-png.rs"))).toBe(true);
 expect(names.some(n=>n.endsWith("🎞️original-jpeg.rs"))).toBe(true);
 expect(names.some(n=>n.endsWith("🎟️reserved-image.rs"))).toBe(true);
 expect(names.some(n=>n.endsWith("🧬️metadata.rs"))).toBe(true);
 for(const row of entries){const path=row.newFileName!.replace(/^b\//,"");const text=existsSync(path)?readFileSync(path,"utf8"):"";expect(applyPatch(text,row)).not.toBe(false);}
});
test("host admission keeps exact owner and signed authority refusal",()=>{
 const entry=parsePatch(patch).find(e=>e.newFileName!.includes("📥️document-load-effects/🟦️.ts"))!;
 const source=applyPatch(readFileSync(entry.newFileName!.replace(/^b\//,""),"utf8"),entry) as string;
 expect(source).toContain("original-media.signed-ingress-unavailable");
 expect(source).toContain("effectOwner.plugin !== host");expect(source).toContain("effectOwner.session.instanceId !== baseSession.instanceId");
});
test("default browser fuel is an outer ceiling and stock is independently bounded",()=>{
 const shard=readFileSync("🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts","utf8");
 expect(shard).toContain("fuel: 50_000_000");
 const bridge=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts","utf8");
 expect(bridge).toContain("BigInt(budget.fuel) < slice.fuel");
 const stock=readFileSync("🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts","utf8");
 expect(stock).toContain("this.#fuel-this.reserveFuel");
});

test("default stock funds the full host ceiling at a gated turn entry",()=>{
 const stock=JSON.parse(readFileSync("🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🔣️stock.json","utf8"));
 const policy=JSON.parse(readFileSync("🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🔁️succession/📋️policy.json","utf8"));
 const fuel=stock.operation.fuel;
 const floor=Math.ceil(fuel/policy.floorDivisor), reserve=Math.ceil(fuel/policy.reserveDivisor);
 expect(fuel).toBe(2**40);expect(floor-reserve).toBe(2**35);
 expect(Math.min(50_000_000,floor-reserve)).toBe(50_000_000);
});
