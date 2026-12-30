import { expect, test } from "bun:test";
import cases from "./native-name-ack-verdict-cases.json";
import { readFileSync } from "node:fs";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🩹️patches/📬️ready-patches-and-publication-acks/🦀️.rs";
const source = readFileSync(root,"utf8");
const candidate = readFileSync(import.meta.dir + "/native-name-ack-verdict.fragment.rs","utf8");
test("owner branch preserves retirement and distinguishes actual revision advance",()=>{
 const start=source.indexOf("pub fn mark_published_ack("), end=source.indexOf("pub fn revision(",start);
 expect(start).toBeGreaterThan(-1); expect(end).toBeGreaterThan(start);
 const old=source.slice(start,end);
 expect(old).toContain("generation != 0 && slot.generation > generation");
 expect(old).toContain("revision == current.0 && revision > slot.acknowledged_revision.0");
 expect(old).toContain("PublishedAckVerdict::Obsolete");
 expect(old).toContain("slot.acknowledged_revision = ui_contract::UiRevision(revision);\n            return Ok(PublishedAckVerdict::Advanced)");
 expect(old).toContain("!= PublishedAckVerdict::Pending");
 expect(candidate).toContain("PublishedAckVerdict::Obsolete");
 expect(candidate).toContain("slot.acknowledged_revision = ui_contract::UiRevision(revision);\n            return Ok(PublishedAckVerdict::Advanced)");
 expect(candidate).toContain("!= PublishedAckVerdict::Pending");
});
test("neutral outcome table distinguishes retirement from advance",()=>{
 for(const row of cases){
  const verdict=row.generation==="older-nonzero"?"obsolete":row.generation!=="current"?"pending":row.loans==="empty"&&row.revision==="new-current"?"advanced":"pending";
  expect(verdict,row.id).toBe(row.verdict); expect(verdict!=="pending",row.id).toBe(row.retire);
 }
});
