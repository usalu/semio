import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync,statSync} from "node:fs";
import {dirname,resolve,sep} from "node:path";

const store=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store");
const publication=resolve(store,"🎮️one-item/📬️publication/🦀️.rs"),canonical=resolve(store,"🧵️canonical-edit/🦀️.rs");
const digest=resolve(store,"🧩️composition/📬️publication/🤝️group/🔏️digest/🦀️.rs"),helper=resolve(store,"🧵️canonical-edit/💰️funded-work/🦀️.rs");

function closure(entry:string,seen=new Set<string>()):Set<string>{
 if(seen.has(entry))return seen;
 seen.add(entry);
 const text=readFileSync(entry,"utf8"),mount=/#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;/gu;
 for(const found of text.matchAll(mount)){const file=resolve(dirname(entry),found[1]!);if(!file.split(sep).some(part=>part.startsWith("🧪️")))closure(file,seen);}
 return seen;
}

test("canonical digest has one owner and both crates remain under their source boundary",()=>{
 const pub=closure(publication),can=closure(canonical),bytes=(files:Set<string>)=>[...files].reduce((n,p)=>n+statSync(p).size,0);
 expect(pub.has(digest)).toBe(false);expect(can.has(digest)).toBe(true);expect(can.has(helper)).toBe(true);
 expect(readFileSync(publication,"utf8")).toContain("pub use semio_os_store_canonical_json::batch_digest;");
 expect(bytes(pub)).toBeLessThanOrEqual(262144-3072);expect(bytes(can)).toBeLessThan(262144);
});

test("funded helpers preserve the exact original implementation",()=>{
 const text=readFileSync(helper,"utf8"),start=text.indexOf("/// 🪙️ Records exactly"),content=text.slice(start);
 expect(start).toBeGreaterThanOrEqual(0);
 expect(createHash("sha256").update(content).digest("hex")).toBe("82ae29426223153ec38cc0b26cb057325bb77349fb9bd4161a9cda77c5563f8c");
});
