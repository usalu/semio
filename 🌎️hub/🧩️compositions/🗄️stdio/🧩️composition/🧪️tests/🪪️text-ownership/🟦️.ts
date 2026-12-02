import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { resolve } from "node:path";
import ownerSchema from "../../🧬️schema/🔣️.json";

const root = resolve(import.meta.dir, "../../../../../..");
const artifacts = resolve(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");

test("text dialect roles keep their identities and move together while Markdown stays in Stdio", async () => {
  const db = new Database(":memory:");
  try {
    for (const [directory, owner] of [["🔤️txt", "stdio-text"], ["📰️xml", "stdio-text"], ["🧾️json", "stdio-text"], ["📊️csv", "stdio-text"], ["📑️tsv", "stdio-text"], ["🌐️html", "stdio-text"], ["📝️md", "stdio"]]) {
      const row = await Bun.file(resolve(artifacts, directory!, "🧩️composition/🔣️.json")).json();
      expect(row.apps.every((app: { owner: string }) => app.owner === owner)).toBe(true);
      expect(row.playgrounds.every((entry: { owner: string }) => entry.owner === owner)).toBe(true);
      for (const entry of row.playgrounds) {
        const parts = /^(.*?)@(.*?)\/(.*?)#editor$/.exec(entry.app);
        expect(parts).not.toBeNull();
        const identity = db.query("SELECT ?1 || char(64) || ?2 || char(47) || ?3 || char(35) || 'editor' AS app").get(parts![1], parts![2], parts![3]) as { app: string };
        expect(identity.app).toBe(entry.app);
      }
    }
  } finally { db.close(); }
});

test("text registration libraries cover each contributed app exactly once", async () => {
  const config = await Bun.file(resolve(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json")).json();
  const validate = new Ajv({ strict: true }).compile(ownerSchema);
  expect(validate(config), JSON.stringify(validate.errors)).toBe(true);
  const invalid = structuredClone(config);
  const invalidOwner = invalid.owners.find((entry: { id: string }) => entry.id === "stdio-text");
  invalidOwner.shards = [invalidOwner.appLibraries[0]];
  expect(validate(invalid)).toBe(false);
  const owner = config.owners.find((entry: { id: string }) => entry.id === "stdio-text");
  const apps = [];
  for (const directory of ["🔤️txt", "📰️xml", "🧾️json", "📊️csv", "📑️tsv", "🌐️html"]) {
    const contribution = await Bun.file(resolve(artifacts, directory, "🧩️composition/🔣️.json")).json();
    apps.push(...contribution.apps.map((app: { variant: string }) => app.variant));
  }
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE apps (variant TEXT PRIMARY KEY)");
    db.run("CREATE TABLE grouped (variant TEXT PRIMARY KEY)");
    for (const variant of apps) db.run("INSERT INTO apps VALUES (?)", [variant]);
    expect(owner.appLibraries).toBeArray();
    for (const library of owner.appLibraries) for (const variant of library.variants) db.run("INSERT INTO grouped VALUES (?)", [variant]);
    expect(db.query("SELECT variant FROM apps EXCEPT SELECT variant FROM grouped").all()).toEqual([]);
    expect(db.query("SELECT variant FROM grouped EXCEPT SELECT variant FROM apps").all()).toEqual([]);
  } finally { db.close(); }
});
