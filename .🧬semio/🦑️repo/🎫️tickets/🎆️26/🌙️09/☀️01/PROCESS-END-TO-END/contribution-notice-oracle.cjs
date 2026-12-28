const assert = require("node:assert/strict");
const fs = require("node:fs");
const _ = require("lodash");
const fixture = JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/notice.json", "utf8"));
for (const row of fixture.cases) {
  const language = _.first(_.split(_.toLower(row.locale), /[-_]/));
  const label = _.get(fixture.labels, language, _.join(_.values(fixture.labels), " | "));
  const cause = row.diagnostic ? ` (${row.diagnostic.code}): ${row.diagnostic.message}` : "";
  assert.equal(row.status === "failed" && row.current ? label + cause : null, row.expected);
}
console.log("Lodash oracle matched all notice cases");
