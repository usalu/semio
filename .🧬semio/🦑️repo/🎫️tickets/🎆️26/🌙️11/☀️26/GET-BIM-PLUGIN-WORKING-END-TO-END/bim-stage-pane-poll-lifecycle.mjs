(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), parent = fs.readFileSync(gen + "schedule-outline-disabled-stable-presented-paint/review.json");
  assert.equal(sha(parent), "127468bf6336eb2c16242a7cf6c46276cb1c67c39fd450c2730d503fd64e0d1f");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, base = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/", rows = [["\uD83E\uDDEC\uFE0Fschema/\uD83D\uDCDC\uFE0Fpane-poll-lifecycle.wit", "bim-pane-poll-lifecycle.wit"], ["\uD83E\uDE9F\uFE0Fwindow/\uD83E\uDEE7\uFE0Ftransient/pane-poll-lifecycle.rs", "bim-pane-poll-lifecycle.rs"]], out = gen + "bim-pane-poll-lifecycle-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const [target, source] of rows) {
    let name = base + target;
    assert(!fs.existsSync(path.join(root, name)));
    assert(!JSON.parse(parent).changes.some((x) => x.path === name));
    const bytes = fs.readFileSync(".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + source), after = sha(bytes);
    fs.writeFileSync(out + after, bytes);
    changes.push({ path: name, before: null, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ parentSha256: sha(parent), reviewSha256: sha(result), changes }));
})();
