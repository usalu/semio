import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

const law = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🚪️natural-file-law/output-cadence.json", "utf8")) as {
  contracts: string[];
  spellings: {wire: string; native: string | null}[];
  requests: {name: string; key: string; reporting_frequency: string; authored: boolean}[];
};

test("only the default wildcard hourly contract collapses in the interchange", () => {
  using db = new Database(":memory:");
  db.run("CREATE TABLE contract (name TEXT NOT NULL COLLATE NOCASE)");
  for (const name of law.contracts) db.run("INSERT INTO contract VALUES (?)", [name]);
  const defaultOutput = db.query(`
    SELECT EXISTS (SELECT 1 FROM contract WHERE name = trim(?1))
      AND trim(?2) IN ('', '*') AND ?3 = 'Hourly' AS builtin
  `);
  for (const request of law.requests) {
    const row = defaultOutput.get(request.name, request.key, request.reporting_frequency) as {builtin: number};
    expect(row.builtin === 0).toBe(request.authored);
  }
});

test("both real codecs use the same complete-tuple test", () => {
  const sources = ["✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🏷️names/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧬️encoder/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs"].map(path => readFileSync(path, "utf8"));
  expect(sources[0]!.includes("pub fn is_contract_output(")).toBe(true);
  expect(sources[1]!.includes("is_contract_output(&requested.name, &requested.key, requested.reporting_frequency)")).toBe(true);
  expect(sources[2]!.includes("is_contract_output(name, key, frequency)")).toBe(true);
});

test("EnergyPlus cadence spelling has a complete independent alias table", () => {
  using db = new Database(":memory:");
  db.run("CREATE TABLE aliases (wire TEXT PRIMARY KEY, native TEXT)");
  const aliases = [
    ["", "Hourly"], ["hourly", "Hourly"], ["detailed", "Timestep"], ["timestep", "Timestep"],
    ["daily", "Daily"], ["monthly", "Monthly"], ["runperiod", "RunPeriod"], ["annual", "RunPeriod"], ["environment", "RunPeriod"],
  ];
  for (const [wire, native] of aliases) db.run("INSERT INTO aliases VALUES (?, ?)", [wire!, native!]);
  const lookup = db.query("SELECT native FROM aliases WHERE wire = lower(trim(?))");
  for (const spelling of law.spellings) {
    const row = lookup.get(spelling.wire) as {native: string} | null;
    expect(row?.native ?? null).toBe(spelling.native);
  }
  expect(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs", "utf8").includes('raw_frequency.and_then(parse_output_cadence)')).toBe(true);
});
