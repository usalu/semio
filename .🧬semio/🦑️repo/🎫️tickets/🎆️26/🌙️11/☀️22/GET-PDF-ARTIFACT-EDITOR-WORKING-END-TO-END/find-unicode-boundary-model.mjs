import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
const base = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/';
const source = readFileSync(base+'🔭️view/🔍️search/🦀️.rs','utf8');
for (const part of [
  'character.to_lowercase()',
  'starts[offset % length] = first.then_some(byte);',
  'if expansion.peek().is_none()',
  'if let Some(first_byte) = starts[start % length]',
  'first_byte..byte + scalar.len_utf8()',
  'if range.start < copied { return true; }',
  'copied = range.end;',
  'self.visit(text, |offset, _|',
]) assert.ok(source.includes(part), part);
const fold = (s, sensitive) => [...s].flatMap(c=>sensitive?[c]:[...c.toLowerCase()]);
function current(c, only) {
 const chars = [...c.text], needle = fold(c.query,c.matchCase), indexed = chars.flatMap((c,i)=>fold(c, false).map(v=>[v,i]));
 const hay = c.matchCase ? chars.map((v,i)=>[v,i]) : indexed;
 const matches = i => needle.length>0 && i+needle.length<=hay.length && (i===0 || hay[i-1][1]!==hay[i][1]) && (i+needle.length===hay.length || hay[i+needle.length-1][1]!==hay[i+needle.length][1]) && needle.every((v,j)=>hay[i+j][0]===v);
 const positions=[]; for (let i=0;i+needle.length<=hay.length && needle.length;i++) if (matches(i)) positions.push(i);
 let result='',copied=0,at=only??0,found=false;
 while (needle.length && at+needle.length<=hay.length) { const hit=matches(at); if (hit && hay[at][1]>=copied) { result+=chars.slice(copied,hay[at][1]).join('')+c.replacement; copied=hay[at+needle.length-1][1]+1;found=true;at+=needle.length; } else at++; if (only!==undefined) break; }
 return {hits:positions,output:found?result+chars.slice(copied).join(''):null};
}
const vectors=JSON.parse(readFileSync(new URL('./find-unicode-boundary-vectors.json',import.meta.url)));
for (const c of vectors.cases) {let r=current(c);assert.deepEqual(r.hits,c.whole,c.name);assert.equal(r.output,c.safe,c.name);assert.deepEqual(c.hits.map(n=>current(c,n).output),c.hits.map((n,i)=>c.whole.includes(n)?c.currentOnly[i]:null),c.name+' active');}
console.log(vectors.cases.length+' boundary source model cases passed');
