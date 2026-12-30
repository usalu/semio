import { Database } from "bun:sqlite";
const root = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema = await Bun.file(root + "/🧬️schema/🧬️mutations/🦀️.rs").text();
const codec = await Bun.file(root + "/🚪️io/💾️binary/🧬️mutations/🦀️.rs").text();
const protocol = await Bun.file(root + "/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio").text();
const kinds = [...schema.match(/pub const KINDS: &\[&str\] = &\[([\s\S]*?)\];/)[1].matchAll(/"([a-z0-9-]+)"/g)].map(x => x[1]);
const refs = [...codec.matchAll(/protocol_record::tag_u8\(WIRE_PROTOCOL, "([a-z0-9-]+)"\)/g)].map(x => x[1]);
const records = [...protocol.matchAll(/^record ([a-z0-9-]+) tag=(\d+)$/gm)].map(x => [x[1], Number(x[2])]);
const db = new Database(":memory:");
db.exec("CREATE TABLE kinds (kind TEXT PRIMARY KEY); CREATE TABLE refs (kind TEXT PRIMARY KEY); CREATE TABLE records (kind TEXT PRIMARY KEY, tag INTEGER UNIQUE CHECK(tag BETWEEN 0 AND 255));");
for (const k of kinds) db.query("INSERT INTO kinds VALUES (?)").run(k);
for (const k of refs) db.query("INSERT INTO refs VALUES (?)").run(k);
for (const [k,t] of records) db.query("INSERT INTO records VALUES (?,?)").run(k,t);
const gaps = db.query("SELECT kind FROM kinds WHERE kind NOT IN (SELECT kind FROM records) UNION ALL SELECT kind FROM records WHERE kind NOT IN (SELECT kind FROM kinds)").all();
const codecGaps = db.query("SELECT kind FROM kinds WHERE kind NOT IN (SELECT kind FROM refs) UNION ALL SELECT kind FROM refs WHERE kind NOT IN (SELECT kind FROM kinds)").all();
if (gaps.length || codecGaps.length) { console.error(JSON.stringify({gaps, codecGaps})); process.exit(1); }
console.log(JSON.stringify({kinds:kinds.length, records:records.length, productRecords:db.query("SELECT tag FROM records WHERE kind = ?").get("change-product-records")}));
