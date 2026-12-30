import { Database } from "bun:sqlite";
const fixture = await Bun.file(process.argv[2]).json();
const database = new Database(":memory:");
database.run("CREATE TABLE sources (ordinal INTEGER, id TEXT)");
const insert = database.prepare("INSERT INTO sources VALUES (?, ?)");
for (const index of fixture.eligible) insert.run(index, fixture.ids[index]);
const find = database.query("SELECT ordinal FROM sources WHERE id = ? COLLATE BINARY ORDER BY ordinal LIMIT 1");
for (const { chunks, ordinal } of fixture.cases) {
  const found = find.get(chunks.join(""))?.ordinal ?? null;
  if (found !== ordinal) throw new Error(JSON.stringify({ chunks, ordinal, found }));
}
console.log(`${fixture.cases.length} filtered asset lookups agree with SQLite BINARY collation`);
