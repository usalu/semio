/** 📖 Checks exact mounted xref bytes with the real retained byte-page owner. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {BytePageWriter} from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/📜️pages/🟦️.ts";
import {RetainedWorkLedger,RetainedWorkTurnCounter} from "../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
const dir=import.meta.dir, law=await Bun.file(new URL("pdf-mounted-xref-law.json",import.meta.url)).json(),schema=await Bun.file(new URL("pdf-mounted-xref-law.schema.json",import.meta.url)).json();
const file=Buffer.from(await Bun.file(new URL("🗑️generated/performance-dec10/fresh-pdf-vector-batch-768-en/export-768.pdf",import.meta.url)).arrayBuffer());
const xref=Number(file.subarray(file.lastIndexOf(Buffer.from("startxref\n"))+10).toString().split("\n")[0]);
const first=file.indexOf(10,file.indexOf(10,xref)+1)+1;
const rows=Array.from({length:law.entries},(_,i)=>file.subarray(first+i*20,first+(i+1)*20));
function rowBytes(row:Uint8Array){let value=Number(Buffer.from(row.subarray(0,10)).toString());const result=Buffer.from("0000000000 00000 f \n");for(let i=9;i>=0;i--){if(value===0)break;result[i]+=value%10;value=Math.floor(value/10)}if(row[17]===110)result[17]=110;return result;}
function writer(){const body=new BytePageWriter(1<<20),counter=new RetainedWorkTurnCounter(),stock={maximumItems:1_000_000,maximumCopyBytes:1<<24,maximumCapacityBytes:1<<24,maximumReleaseBytes:1<<24,maximumDepth:64};const used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};function run(fn:(work:RetainedWorkLedger,turn:any)=>any,change:Record<string,number>={}){const offered={maximumItems:1,maximumCopyBytes:stock.maximumCopyBytes-used.copiedBytes,maximumCapacityBytes:stock.maximumCapacityBytes-used.retainedCapacityBytes,maximumReleaseBytes:stock.maximumReleaseBytes-used.releasedBytes,maximumDepth:64,...change};const work=new RetainedWorkLedger(offered),turn=counter.beginTurn();let value;try{value=fn(work,turn)}finally{counter.endTurn(turn)}const receipt=work.receipt;for(const k of Object.keys(used) as (keyof typeof used)[])used[k]+=receipt[k];return{value,receipt};}function write(byte:number){for(let i=0;i<100;i++){if(run((work,turn)=>body.write(byte,work,turn)).value)return;}throw Error("page write stalled");}function retire(){const closing=body.intoRetirement();for(let i=0;i<100000;i++){const work=new RetainedWorkLedger({maximumItems:1,maximumCopyBytes:stock.maximumCopyBytes-used.copiedBytes,maximumCapacityBytes:stock.maximumCapacityBytes-used.retainedCapacityBytes,maximumReleaseBytes:stock.maximumReleaseBytes-used.releasedBytes,maximumDepth:64});const value=closing.advance(1,work);const receipt=work.receipt;for(const k of Object.keys(used) as (keyof typeof used)[])used[k]+=receipt[k];if(value.done){expect(used.releasedBytes).toBe(used.retainedCapacityBytes);return;}}throw Error("retirement stalled");}return{body,write,run,retire,used};}
test("mounted free list and fixed decimal records survive actual funded page storage",()=>{
 expect(new Ajv().validate(schema,law)).toBe(true);expect(file.length).toBe(law.bytes);expect(new Bun.CryptoHasher("sha256").update(file).digest("hex")).toBe(law.sha256);
 expect(file.subarray(xref,first).toString()).toBe(`xref\n0 ${law.entries}\n`);expect(rows[0]!.subarray(10).toString()).toBe(" 65535 f \n");
 const db=new Database(":memory:");db.run("CREATE TABLE free(id INTEGER PRIMARY KEY, next INTEGER NOT NULL)");let live=0,free=0;const actual=[] as Buffer[];
 db.transaction(()=>{for(let id=1;id<rows.length;id++){const row=rows[id]!,offset=Number(row.subarray(0,10).toString());if(row[17]===110){live++;expect(file.subarray(offset,offset+String(id).length+7).toString().startsWith(`${id} 0 obj\n`)).toBe(true)}else{free++;db.run("INSERT INTO free VALUES (?,?)",[id,offset]);}actual.push(rowBytes(row));}})();
 expect(live).toBe(law.live);expect(free+1).toBe(law.free);let id=Number(rows[0]!.subarray(0,10).toString()),seen=0;while(id!==0){const next=db.query("SELECT next FROM free WHERE id=?").get(id) as {next:number}|null;expect(next).not.toBeNull();id=next!.next;seen++;if(seen>free)throw Error("free cycle");}expect(seen).toBe(free);const outOfOrder=db.query("SELECT COUNT(*) AS n FROM free AS f WHERE f.next != COALESCE((SELECT MIN(id) FROM free AS g WHERE g.id > f.id),0)").get() as {n:number};expect(outOfOrder.n).toBe(0);db.close();
 const expected=Buffer.concat(rows.slice(1)),encoded=Buffer.concat(actual);expect(encoded.equals(expected)).toBe(true);
 const owner=writer(),prefix=(first+20)%law.pageBytes;for(let i=0;i<prefix;i++)owner.write(0);
 const before=owner.body.byteLength,denied=owner.run((work,turn)=>owner.body.write(0,work,turn),{maximumCopyBytes:0});expect(denied.value).toBe(false);expect(owner.body.byteLength).toBe(before);expect(denied.receipt.copiedBytes).toBe(0);
 for(const byte of encoded)owner.write(byte);const output=Buffer.concat(Array.from({length:owner.body.length},(_,i)=>Buffer.from(owner.body.at(i)!)));expect(output.subarray(prefix).equals(expected)).toBe(true);owner.retire();
},30000);
test("partial fixed records cancel into funded empty retirement",()=>{
 const record=rowBytes(rows[1]!);for(const cut of [1,19,20,3071,3072,3073]){const owner=writer();for(let i=0;i<cut;i++)owner.write(record[i%20]!);expect(owner.body.byteLength).toBe(cut);owner.retire();expect(()=>owner.body.at(0)).toThrow();}
},30000);

test("fixed records cover the allowed offset limit against SQLite formatting",()=>{
 const db=new Database(":memory:");
 for(const value of [0,1,9,10,3071,3072,99_999,67_108_863])for(const kind of ["f","n"]){
  const row=db.query("SELECT printf('%010d 00000 %s ',?,?) || char(10) AS row").get(value,kind) as {row:string};
  const actual=rowBytes(Buffer.from(row.row));expect(actual.length).toBe(20);expect(actual.toString()).toBe(row.row);
 }
 db.close();
});
