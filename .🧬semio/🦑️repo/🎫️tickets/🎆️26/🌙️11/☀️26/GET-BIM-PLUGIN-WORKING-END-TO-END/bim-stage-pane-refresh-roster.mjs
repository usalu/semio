(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-pane-refresh-surface-scope-stage/", out = gen + "bim-pane-refresh-roster-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "d1a5b4b811db55300654ae56d6c9b0c52d4863f1541db89e5f673a087704b573");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const row = JSON.parse(review).changes.find((x) => x.path.endsWith("surfaces/\uD83E\uDD80\uFE0F.rs"));
  let s = fs.readFileSync(base + row.after, "utf8");
  assert.equal(sha(s), row.after);
  const anchor = '#[path="lease.rs"]';
  assert.equal(s.split(anchor).length, 2);
  s = s.replace(anchor, `#[path="refresh-roster.rs"]
pub mod refresh_roster;
` + anchor);
  const sibling = row.path.replace("\uD83E\uDD80\uFE0F.rs", "refresh-roster.rs");
  assert(!fs.existsSync(path.join(JSON.parse(receipt).root, sibling)));
  const content = fs.readFileSync(".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "bim-pane-refresh-roster.rs");
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const [target, before, value] of [[row.path, row.after, Buffer.from(s)], [sibling, null, content]]) {
    const after = sha(value);
    fs.writeFileSync(out + after, value);
    changes.push({ path: target, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
