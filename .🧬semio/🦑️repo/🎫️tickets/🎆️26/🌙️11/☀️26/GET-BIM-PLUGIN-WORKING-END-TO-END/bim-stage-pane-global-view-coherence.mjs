(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-pane-refresh-roster-stage/", out = gen + "bim-pane-global-view-coherence-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), b = fs.readFileSync(base + "review.json");
  assert.equal(sha(b), "01cc5c83ab4f93432712ca51094368ce82a46e9cebf106ad8ed998e2d22e915c");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const row = JSON.parse(b).changes.find((x) => x.path.endsWith("surfaces/\uD83E\uDD80\uFE0F.rs"));
  let s = fs.readFileSync(base + row.after, "utf8");
  assert.equal(sha(s), row.after);
  const anchor = '#[path="refresh-roster.rs"]';
  assert.equal(s.split(anchor).length, 2);
  s = s.replace(anchor, `#[path="refresh-coherence.rs"]
pub mod refresh_coherence;
` + anchor);
  const sibling = row.path.replace("\uD83E\uDD80\uFE0F.rs", "refresh-coherence.rs");
  assert(!fs.existsSync(path.join(JSON.parse(receipt).root, sibling)));
  const value = fs.readFileSync(".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "bim-pane-global-view-coherence.rs");
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const [target, before, bytes] of [[row.path, row.after, Buffer.from(s)], [sibling, null, value]]) {
    const after = sha(bytes);
    fs.writeFileSync(out + after, bytes);
    changes.push({ path: target, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
