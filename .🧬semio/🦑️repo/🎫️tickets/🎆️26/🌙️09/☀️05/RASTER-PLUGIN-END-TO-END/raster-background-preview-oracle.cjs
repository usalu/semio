const fs = require("node:fs"), path = require("node:path"), _ = require("lodash"), Ajv = require("ajv/dist/2020");
const read = file => JSON.parse(fs.readFileSync(path.join(__dirname, "site", file), "utf8"));
const fixture = read("raster-background-preview.json"), validate = new Ajv().compile(read("raster-background-preview.schema.json"));
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
let checks = 0;
for (const test of fixture.cases) {
  let s = { phase: "idle", lease: false, refresh: false, visible: "icon", closing: false };
  for (const {event: e, expect} of test.steps) {
    if (e.kind === "admit" && e.grant && s.phase === "idle") { s.phase = "working"; s.lease = true; }
    if (e.kind === "finish" && s.phase === "working") {
      if (_.isEqual(fixture.identity, e.current)) { s.phase = "ready"; s.refresh = true; }
      else s.phase = "closing";
    }
    if (e.kind === "cancel" && s.phase === "working") s.phase = "closing";
    if (e.kind === "close") { s.phase = "closing"; s.closing = true; s.refresh = false; s.visible = "icon"; }
    if (e.kind === "retire" && e.grant) {
      s.lease = false;
      if (s.phase === "closing") s.phase = s.closing ? "closed" : "idle";
    }
    if (e.kind === "refresh" && s.phase === "ready" && s.refresh) { s.visible = "preview"; s.refresh = false; }
    if (!_.isEqual(s, expect)) throw Error(test.name + " " + e.kind + " " + JSON.stringify(s));
    checks++;
  }
}
console.log(fixture.cases.length + " background cases / " + checks + " transitions agree with lodash");
