
import Parser from "web-tree-sitter";
import Ajv from "ajv";
const base = ".\u{1f9ec}semio/\u{1f991}\uFE0Frepo/\u{1f3ab}\uFE0Ftickets/\u{1f386}\uFE0F26/\u{1f319}\uFE0F12/\u2600\uFE0F24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY";
const dir = "\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f50c}\uFE0Fplugin/\u{1f4dc}\uFE0Fdeclaration/\u{1f39e}\uFE0Fmedia/\u{1f4e5}\uFE0Foriginal-media";
const fixture = await Bun.file(dir + "/natural-source-late-cancel.json").json();
const validate = new Ajv({allErrors:true}).compile({type:"object",required:["extent","cases"],additionalProperties:false,properties:{extent:{const:4},cases:{type:"array",minItems:2,maxItems:2,items:{type:"object",required:["published","matching","foreign","terminal","afterTerminal"],additionalProperties:false,properties:{published:{type:"boolean"},matching:{enum:["Pending","Stale"]},foreign:{const:"Stale"},terminal:{enum:["Accepted","Refused"]},afterTerminal:{const:"Stale"}}}}}});
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
for (const row of fixture.cases) {
  const oracle = row.published ? {matching:"Pending", terminal:"Accepted"} : {matching:"Stale", terminal:"Refused"};
  for (const [k,v] of Object.entries(oracle)) if(row[k]!==v) throw Error(k);
}
const old = 'if self.authenticated(control, current, true, cx)?.is_none() || matches!(self.stage, Stage::Published | Stage::Failed) {\n            return Ok(Stale);\n        }';
const replacement = 'if self.authenticated(control, current, true, cx)?.is_none() {\n            return Ok(Stale);\n        }\n        if self.stage == Stage::Published {\n            return Ok(if self.terminal_receipt_sent { Stale } else { Pending });\n        }\n        if self.stage == Stage::Failed {\n            return Ok(Stale);\n        }';
const source = await Bun.file(dir + "/\u{1f4e5}\uFE0Fnatural-source.rs").text();
if(source.split(old).length !== 2) throw Error("owner anchor changed");
const tests = (await Bun.file(dir + "/natural-source-test.rs").text()) + "\n" + await Bun.file(base + "/natural-source-late-cancel.rs.pending").text();
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
for (const [label,body] of [["proposed owner",source.replace(old,replacement)],["native test",tests]]) {
  if (parser.parse(body).rootNode.hasError()) throw Error(label + " syntax");
}
console.log("AJV fixture: 2 cases valid; independent expected states: 2/2; current owner: RED (Published => Stale); proposed owner and native test: Rust syntax parsed. Native test not compiled or run.");
