(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-pane-poll-app-scheduler-stage/", out = gen + "bim-pane-poll-custody-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "e21e5fe73449ebe055674d94967045aa7b311606a5012a10d9d5b41622d2c10d");
  const native = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(native), nativePin);
  const row = JSON.parse(review).changes.find((x) => x.path.includes("\uD83E\uDDFE\uFE0Ftyped-operations/\uD83E\uDD80\uFE0F.rs")), original = fs.readFileSync(base + row.after);
  assert.equal(sha(original), row.after);
  let s = original.toString();
  const anchor = '#[path="response.rs"]';
  assert.equal(s.split(anchor).length, 2);
  s = s.replace(anchor, `#[path="pane-poll-custody.rs"]
mod pane_poll_custody;

` + anchor);
  const sibling = row.path.replace("\uD83E\uDD80\uFE0F.rs", "pane-poll-custody.rs");
  assert(!fs.existsSync(path.join(JSON.parse(native).root, sibling)));
  const bytes = fs.readFileSync(".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "bim-pane-poll-custody.rs");
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const [target, before, b] of [[row.path, row.after, Buffer.from(s)], [sibling, null, bytes]]) {
    const after = sha(b);
    fs.writeFileSync(out + after, b);
    changes.push({ path: target, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
