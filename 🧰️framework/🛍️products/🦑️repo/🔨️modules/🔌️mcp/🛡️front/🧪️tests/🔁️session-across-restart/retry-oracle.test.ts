import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import vectors from"../../🧭️supervisor/backoff-vectors.json";

test("front retry vectors agree with independent SQLite arithmetic",()=>{using db=new Database(":memory:");for(const row of vectors){const actual=db.query("select min(?1, ?2 * (1 << min(max(?3 - 1, 0), 16))) as delay").get(row.maximum,row.first,row.attempts) as {delay:number};expect(actual.delay).toBe(row.delay);}});
