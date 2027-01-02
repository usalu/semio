import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

const law = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/series-cadence.json", "utf8")) as {
  zoneName: string;
  zoneIds: number[];
  hours: number;
  temperatures: {hour: number; celsius: number}[];
  otherZoneOffsetCelsius: number;
  periods: {id: string; en: string; de: string; firstCelsius: number; binHours: number}[];
};

test("series cadence carries a distinct physical observation and identity", () => {
  using db = new Database(":memory:");
  db.run("CREATE TABLE readings (zone INTEGER, hour INTEGER, celsius REAL)");
  db.run("CREATE TABLE exported (heading TEXT PRIMARY KEY, first_celsius REAL)");
  const record = db.query("INSERT INTO readings VALUES (?, ?, ?)");
  for (const [index, zone] of law.zoneIds.entries()) for (let hour = 0; hour < law.hours; hour++) {
    const celsius = law.temperatures.find(row => row.hour === hour)?.celsius ?? 10;
    record.run(zone, hour, celsius + index * law.otherZoneOffsetCelsius);
  }
  expect(new Set(law.periods.map(period => period.id)).size).toBe(law.periods.length);
  for (const [index, zone] of law.zoneIds.entries()) for (const period of law.periods) {
    const {value} = db.query("SELECT round(avg(celsius), 3) AS value FROM readings WHERE zone = ? AND hour < ?")
      .get(zone, period.binHours) as {value: number};
    expect(value).toBe(period.firstCelsius + index * law.otherZoneOffsetCelsius);
    db.run("INSERT INTO exported VALUES (?, ?)", [`${law.zoneName} (#${zone}): Air temperature [°C] · ${period.en}`, value]);
  }
  expect(db.query("SELECT count(*) AS total FROM exported").get()).toEqual({total: law.zoneIds.length * law.periods.length});
});

test("the mounted report gives both the selector and CSV a cadence label", () => {
  const report = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🦀️.rs", "utf8");
  expect(report.includes('format!("series{}:{period_id}", series.spec.quantity.code())')).toBe(true);
  expect(report.match(/series_label\(series\.spec\.quantity, (?:cadence|period_label), locale\)/gu)?.length).toBe(2);
});
