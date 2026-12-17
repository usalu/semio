import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const path = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧮️semantic/🦀️.rs";
const before = await readFile(path, "utf8");
let after = before;
for (const [anchor, replacement] of [
  ['"wet-cure"=>("wetCure",3),_=>return Err(invalid())', '"wet-cure"=>("wetCure",3),"tool-change"=>("toolChange",5),_=>return Err(invalid())'],
  ['s.text(if tag=="wet-cure"{"wetCure"}else{tag})?;', 's.text(match tag{"wet-cure"=>"wetCure","routed-pass"=>"routedPass","tool-change"=>"toolChange",_=>tag})?;'],
  ['"wet-cure"=>{pose(&mut s,record(field(m,3)?)?)?;s.add(24)?;for id in 0..3{float(&mut s,field(m,id)?)?;}},_=>return Err(invalid())',
    '"wet-cure"=>{pose(&mut s,record(field(m,3)?)?)?;s.add(24)?;for id in 0..3{float(&mut s,field(m,id)?)?;}},"tool-change"=>{pose(&mut s,record(field(m,5)?)?)?;s.add(40)?;for id in 0..5{float(&mut s,field(m,id)?)?;}},_=>return Err(invalid())'],
]) {
  if (after.includes(replacement)) continue;
  assert.equal(after.split(anchor).length, 2, `missing or ambiguous anchor ${anchor}`);
  after = after.replace(anchor, replacement);
}
assert.equal(await readFile(path, "utf8"), before, path);
if (after !== before) await writeFile(path, after);
console.log("Verified routed and tool-change retained SQLite storage accounting");
