import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import law from "./portable-weather-mutation.json";

test("the compound weather replacement restores both previous fields exactly", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE state (link TEXT NOT NULL, capture TEXT NOT NULL)");
  const insert = db.query("INSERT INTO state VALUES (?, ?)");
  const replace = db.query("UPDATE state SET link = ?, capture = ?");
  for (const row of law.cases) {
    db.run("DELETE FROM state");
    insert.run(JSON.stringify(row.before.weatherLink), JSON.stringify(row.before.portableWeather));
    const inverse = db.query("SELECT link, capture FROM state").get() as {link: string; capture: string};
    replace.run(JSON.stringify(row.after.weatherLink), JSON.stringify(row.after.portableWeather));
    const after = db.query("SELECT link, capture FROM state").get() as {link: string; capture: string};
    expect({weatherLink: JSON.parse(after.link), portableWeather: JSON.parse(after.capture)}, row.name).toEqual(row.after);
    replace.run(inverse.link, inverse.capture);
    const restored = db.query("SELECT link, capture FROM state").get() as {link: string; capture: string};
    expect({weatherLink: JSON.parse(restored.link), portableWeather: JSON.parse(restored.capture)}, row.name).toEqual(row.before);
  }
  db.close();
});
