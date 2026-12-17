import { dirname, join } from "node:path";
const [ticket, writer, mode] = process.argv.slice(2);
if (!ticket || !writer || !["test", "plan", "apply"].includes(mode)) throw Error("ticket, writer and mode required");
const test = join(dirname(writer), "🧪️tests", "🦀️.rs");
const fixture = join(dirname(test), "xref-records.json");
if (mode === "test") {
 const before = await Bun.file(test).text();
 if (before.includes("fn pdf_write_paged_xref_records_match_document_and_work_bound")) throw Error("fixture already installed");
 const eol = before.includes("\r\n") ? "\r\n" : "\n";
 const testTail = (await Bun.file(join(ticket,"pdf-native-xref-test.rs.txt")).text()).replaceAll("\n",eol);
 const law = await Bun.file(join(ticket,"pdf-xref-records.json")).text();
 if (await Bun.file(fixture).exists() || before !== await Bun.file(test).text()) throw Error("test source changed");
 await Bun.write(fixture,law);
 await Bun.write(test,before + testTail);
 process.exit(0);
}
const before = await Bun.file(writer).text();
const eol = before.includes("\r\n") ? "\r\n" : "\n";
let next = before.replaceAll("\r\n","\n");
function edit(anchor, replacement) {
 if (next.split(anchor).length !== 2) throw Error(anchor);
 next = next.replace(anchor,replacement);
}
edit("phase:u8,node:usize", "phase:u8,xref_record_at:usize,node:usize");
edit("phase:0,node:0", "phase:0,xref_record_at:0,node:0");
edit("const DEFAULT_STATE: usize = 4;", "const DEFAULT_STATE: usize = 4;\nconst XREF_RECORD_BYTES: usize = 20;");
edit(" fn reset_path(", [
" fn xref_record_pending(&self) -> bool {",
"     self.pending.at == self.pending.len && self.phase == 51 && self.object < self.owners.objects.len()",
" }",
" fn reset_path("
].join("\n"));
edit("    if self.pending.at < self.pending.len {\n        let target = if self.destination == 0 { &self", "    let direct_xref = self.xref_record_pending();\n    if direct_xref || self.pending.at < self.pending.len {\n        let target = if self.destination == 0 { &self");
edit("            let copy_bytes = (self.pending.len - self.pending.at).min(PAGE - page.len());", [
"            let remaining = if direct_xref { XREF_RECORD_BYTES - self.xref_record_at } else { self.pending.len - self.pending.at };",
"            let copy_bytes = remaining.min(PAGE - page.len());"
].join("\n"));
edit("    if self.pending.at < self.pending.len {\n        let target = if self.destination == 0 { &mut", [
"    let direct_xref = self.xref_record_pending();",
"    if direct_xref || self.pending.at < self.pending.len {",
"        let xref = direct_xref.then(|| (self.owners.offsets[self.object], self.owners.objects[self.object].is_some()));",
"        let target = if self.destination == 0 { &mut"
].join("\n"));
edit("        let count = (self.pending.len - self.pending.at).min(PAGE - page.len());", [
"        let remaining = if direct_xref { XREF_RECORD_BYTES - self.xref_record_at } else { self.pending.len - self.pending.at };",
"        let count = remaining.min(PAGE - page.len());"
].join("\n"));
edit("        page.extend_from_slice(&self.pending.bytes[self.pending.at..self.pending.at + count]);\n        self.pending.at += count;", [
"        if let Some((mut offset, in_use)) = xref {",
"            let mut record = *b\"0000000000 00000 f \\n\";",
"            for digit in record[..10].iter_mut().rev() {",
"                if offset == 0 { break; }",
"                *digit += (offset % 10) as u8;",
"                offset /= 10;",
"            }",
"            if in_use { record[17] = b'n'; }",
"            let end = self.xref_record_at + count;",
"            page.extend_from_slice(&record[self.xref_record_at..end]);",
"            if end == XREF_RECORD_BYTES {",
"                self.object += 1;",
"                self.xref_record_at = 0;",
"            } else {",
"                self.xref_record_at = end;",
"            }",
"        } else {",
"            page.extend_from_slice(&self.pending.bytes[self.pending.at..self.pending.at + count]);",
"            self.pending.at += count;",
"        }"
].join("\n"));
edit(
'   51=>{if self.object<objects.len(){let index=self.object;self.object+=1;write!(out,"{:010} 00000 {} \\n",self.owners.offsets[index],if objects.get(index).unwrap().is_some(){"n"}else{"f"})?;}else{write!(out,"trailer\\n<< /Size {} /Root 1 0 R >>\\nstartxref\\n{}\\n%%EOF\\n",objects.len(),self.xref)?;self.phase=60;}},',
'   51=>{write!(out,"trailer\\n<< /Size {} /Root 1 0 R >>\\nstartxref\\n{}\\n%%EOF\\n",objects.len(),self.xref)?;self.phase=60;},'
);
if (mode === "plan") { if (process.argv[5]) await Bun.write(process.argv[5],next.replaceAll("\n",eol)); console.log(new Bun.CryptoHasher("sha256").update(before).digest("hex"),new Bun.CryptoHasher("sha256").update(next.replaceAll("\n",eol)).digest("hex")); process.exit(0); }
if (await Bun.file(writer).text() !== before) throw Error("writer changed");
await Bun.write(writer,next.replaceAll("\n",eol));
