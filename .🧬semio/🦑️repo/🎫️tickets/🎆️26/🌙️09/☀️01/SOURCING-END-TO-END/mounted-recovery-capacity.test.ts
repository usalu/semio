import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import rows from"./mounted-recovery-capacity.json";
import{mountedRustRecoveryCapacityV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
test("both mounted Rust recovery targets use the one-job command class",()=>{const db=new Database(":memory:");for(const row of rows){const o=db.query("select (?1=?2 or ?1=?3) as yes").get(row.kind,"restore-mounted-rust","settle-missing-mounted-rust") as{yes:number};expect(Boolean(o.yes)).toBe(row.command);expect(mountedRustRecoveryCapacityV1(row.kind)).toBe(row.command);}db.close();});
