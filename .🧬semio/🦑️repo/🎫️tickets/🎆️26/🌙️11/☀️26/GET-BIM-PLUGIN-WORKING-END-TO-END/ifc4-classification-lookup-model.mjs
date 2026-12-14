import assert from "node:assert/strict";
const enc = new TextEncoder();
function lookup(catalog, system, code, grant = 1) {
  const keys = [enc.encode(system), enc.encode(code)];
  let phase = 0, si = 0, ei = 0, at = 0, turns = 0;
  if (!grant) return { status: "pending", turns };
  while (turns++ < 4096) {
    if (phase === 0 && si === catalog.length) return { status: "missing-system", turns };
    const row = catalog[si];
    if (phase === 1 && ei === row.codes.length) return { status: "missing-code", turns };
    const candidate = enc.encode(phase === 0 ? row.system : row.codes[ei].code);
    const wanted = keys[phase];
    const a = wanted[at], b = candidate[at];
    if (a !== undefined && b !== undefined && a === b) { at++; continue; }
    if (a === undefined && b === undefined) {
      if (!phase) { phase = 1; ei = 0; at = 0; continue; }
      return { status: "found", ref: row.codes[ei].ref, turns };
    }
    if (!phase) si++; else ei++;
    at = 0;
  }
  throw Error("nontermination");
}
const catalog = [
  { system: "cs-din-276", codes: [{code:"331",ref:48},{code:"334",ref:51}] },
  { system: "cs-omniclass-23", codes: [{code:"23-17 23 17",ref:72}] },
  { system: "cs-uniclass", codes: [{code:"EF_25_10",ref:76},{code:"EF_25_10_25",ref:77}] },
];
assert.deepEqual(lookup(catalog,"cs-din-276","334",0),{status:"pending",turns:0});
assert.equal(lookup(catalog,"cs-din-276","334").ref,51);
assert.equal(lookup(catalog,"cs-uniclass","EF_25_10_25").ref,77);
assert.equal(lookup(catalog,"cs-uniclass","EF_25_10_2").status,"missing-code");
assert.equal(lookup(catalog,"cs-unknown","331").status,"missing-system");
assert.equal(lookup([{system:"Sü",codes:[{code:"å",ref:8}]}],"Sü","å").ref,8);
assert.equal(lookup([{system:"Sü",codes:[{code:"å",ref:8}]}],"Sü","ä").status,"missing-code");
console.log("classification byte lookup model: seven cases passed");
