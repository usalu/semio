import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./atomic-issuance-boundary.json";
import schema from "./atomic-issuance-boundary.schema.json";
import candidates from "./atomic-candidate.json";

/** 🧭 Checks the existing single-row authority without manufacturing a whole-group receipt. */
test("single-row issuer cannot attest atomic group equality",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 using db=new Database(":memory:");
 const query=db.query("SELECT CASE WHEN json_extract(?1,'$.scope.issuance')<>json_extract(?1,'$.current.issuance') OR json_extract(?1,'$.scope.authority')<>json_extract(?1,'$.current.authority') OR json_extract(?1,'$.scope.revision')<>json_extract(?1,'$.current.revision') THEN 'stale' WHEN NOT EXISTS(SELECT 1 FROM json_each(?1,'$.committedIds') WHERE value=json_extract(?1,'$.originalIds[0]')) THEN 'absent' WHEN ?2 THEN 'group-refused' ELSE 'parent-only' END AS result");
 for(const row of fixture.cases){const candidate=candidates.cases.find(value=>value.id===row.candidateCase);expect(candidate,row.id).toBeDefined();expect((query.get(JSON.stringify(candidate),row.group?1:0) as {result:string}).result,row.id).toBe(row.expected);}
 const store=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs","utf8");
 expect(store).toContain("meta.group_id.is_some()");expect(store).toContain("pub fn committed_edit_read_key(");
 const probe=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs","utf8");expect(probe).toContain("ArchiveAuthorityUnavailable");
 const draft=readFileSync(new URL("./atomic-candidate.rs",import.meta.url),"utf8");expect(draft).not.toContain("pub(super) pub(super)");expect(draft).toContain("MatchedIdsOnly");
});
