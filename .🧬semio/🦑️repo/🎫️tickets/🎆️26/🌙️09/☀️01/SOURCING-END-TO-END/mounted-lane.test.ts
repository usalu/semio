import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import cases from"./mounted-lane.json";
import{requireMountedRustLaneV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🟦️.ts";
test("mounted lane observations match SQLite acceptance",()=>{const db=new Database(":memory:");for(const row of cases){const r=row.request,o=row.observed;const oracle=db.query("select (?1=?2 and ?3=?4 and ?5=?6 and ?7=?8 and ?9=?10 and ?11=1 and ?12=0) as accepted").get(r.volumeUuid,o.volumeUuid,r.lane,o.lane,r.laneInode,o.laneInode,r.productKey,o.productKey,r.sourceDigest,o.sourceDigest,o.caseSensitive?1:0,o.activeHolders) as{accepted:number};expect(Boolean(oracle.accepted)).toBe(row.valid);if(row.valid)expect(()=>requireMountedRustLaneV1(r,o)).not.toThrow();else expect(()=>requireMountedRustLaneV1(r,o)).toThrow();}db.close();});
