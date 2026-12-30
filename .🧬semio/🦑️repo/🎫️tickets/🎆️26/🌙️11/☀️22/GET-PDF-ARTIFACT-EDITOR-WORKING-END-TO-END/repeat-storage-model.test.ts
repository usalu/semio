import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

type Row = { key: string; hex?: string; length?: number };
type Case = { id: string; exclude: string[]; rows?: Row[]; generate?: {prefix:string;count:number;hex:string}; target:string|null; expect?:string|null; error?:string };
const law = JSON.parse(readFileSync(new URL("./repeat-storage-vectors.json", import.meta.url), "utf8")) as { cases: Case[]; hashChanges: { first: string; second: string } };
const digest = (hex: string) => createHash("sha256").update(Buffer.from(hex, "hex")).digest("hex");
function select(c: Case): { key: string; bytes: number; sha256: string } | null {
  const rows = c.rows ?? Array.from({length:c.generate!.count}, (_, index) => ({key:c.generate!.prefix + index,hex:c.generate!.hex}));
  const keys = c.target === null
    ? rows.map(row => row.key).filter(key => key.includes("\0") && !key.startsWith("blob\0") && !key.endsWith("\0os.config.local-catalog") && !c.exclude.includes(key))
    : [c.target];
  if (keys.length > 32) throw new Error("Too many candidate archives");
  const values = keys.flatMap(key => {
    const row=rows.find(value=>value.key===key);if(!row)return [];
    const bytes=row.length ?? Buffer.from(row.hex ?? "", "hex").length;
    return bytes>0?[{key,bytes,hex:row.hex}]:[];
  }).sort((a,b)=>b.bytes-a.bytes);
  const selected=values[0];if(!selected)return null;
  if(selected.bytes>128*1024*1024)throw new Error("Archive exceeds the repeat probe bound");
  return {key:selected.key,bytes:selected.bytes,sha256:digest(selected.hex!)};
}
test("opaque post-open selection, exact pin and bounded candidate handling",()=>{
  for(const c of law.cases){
    if(c.error) expect(()=>select(c)).toThrow(c.error);
    else expect(select(c)?.key ?? null).toBe(c.expect);
  }
});
test("equal byte lengths still require a changed archive digest",()=>{
  const {first,second}=law.hashChanges;
  expect(Buffer.from(first,"hex").length).toBe(Buffer.from(second,"hex").length);
  expect(digest(first)).not.toBe(digest(second));
});

test("folder GET selects only the published effective archive",()=>{
  const vectors=JSON.parse(readFileSync(new URL("./repeat-storage-vectors.json",import.meta.url),"utf8"));
  for(const row of vectors.mirrorCases){
    const actual=row.state===null||row.state==="generic" ? row.top : row.state==="published"&&row.stagedAggregate===row.aggregate ? row.staged : null;
    expect(actual).toBe(row.expect);
  }
});
