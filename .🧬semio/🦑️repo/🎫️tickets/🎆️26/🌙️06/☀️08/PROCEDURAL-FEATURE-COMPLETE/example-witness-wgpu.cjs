const fs=require('fs'),path=require('path');
const actor='🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation';
const actorEntry='🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🖼️wire-turn/🟦️.ts';
const publicEntry='🧰️framework/📦️packages/🟦️typescript/🎭️actor/🖼️wire-turn/🟦️.ts';
const wgpu='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/';
const bridge=wgpu+'🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts';
const native=wgpu+'📡️kernel-protocol/📥️lifted/📬️kernel-replay-client/📄️typed-result/🦀️.rs';
const runner=wgpu+'🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs';
const edits=new Map();
function replace(p,a,b){let s=edits.get(p)??fs.readFileSync(p,'utf8');if(s.split(a).length!==2)throw Error('expected exactly one anchor: '+p+' '+a.slice(0,100));edits.set(p,s.replace(a,b));}
const decoder=`/** 🧾️ A closed successful document-publication witness, or an invalid tagged body. */
export type TerminalPublication = { readonly kind: "none" | "multiple" | "invalid" } | { readonly kind: "one"; readonly sequence: number; readonly attempt: number };
const MAGIC = Uint8Array.of(0xff, ...new TextEncoder().encode("semio.typed-operation-success.v1\\0"));
/** 🔍️ Decodes the exact success namespace; null preserves existing UTF-8 cancellation and fault bodies. */
export function decodeTerminalPublication(payload: Uint8Array): TerminalPublication | null {
  if (payload[0] !== 0xff) return null;
  if (payload.length < MAGIC.length + 1 || !MAGIC.every((byte, index) => payload[index] === byte)) return { kind: "invalid" };
  const tag = payload[MAGIC.length];
  if (tag === 0 && payload.length === MAGIC.length + 1) return { kind: "none" };
  if (tag === 2 && payload.length === MAGIC.length + 1) return { kind: "multiple" };
  if (tag === 1 && payload.length === MAGIC.length + 6) return { kind: "one", sequence: new DataView(payload.buffer, payload.byteOffset + MAGIC.length + 1, 4).getUint32(0, true), attempt: payload[MAGIC.length + 5]! };
  return { kind: "invalid" };
}
`;
if(fs.existsSync(actor+'/terminal-publication.ts'))throw Error('decoder already exists');
edits.set(actor+'/terminal-publication.ts',decoder);
replace(actorEntry,'/** 🖼️ Public entry', 'export { decodeTerminalPublication } from "../../../🖼️wire-turn/📬️typed-operation/terminal-publication.ts";\nexport type { TerminalPublication } from "../../../🖼️wire-turn/📬️typed-operation/terminal-publication.ts";\n/** 🖼️ Public entry');
replace(publicEntry,'/** 🧩️ Public', 'export { decodeTerminalPublication } from "@semio-tech/framework-actor/wire-turn";\nexport type { TerminalPublication } from "@semio-tech/framework-actor/wire-turn";\n/** 🧩️ Public');
replace(bridge,'import { typedOperationResult } from "@semio-tech/framework/actor/wire-turn";', 'import { decodeTerminalPublication, typedOperationResult } from "@semio-tech/framework/actor/wire-turn";');
replace(bridge,'      const downloads = turn.effects.filter', '      for (const page of scan.pages) {\n        if (page.token.receiver !== this.instanceId) throw new Error("wgpu-typed-operation.receiver-mismatch");\n        if (page.lane === 10 && decodeTerminalPublication(page.payload)?.kind === "invalid") throw new Error("wgpu-typed-operation.invalid-terminal-publication");\n      }\n      const downloads = turn.effects.filter');
replace(native,'use semio_framework_actor::typed_operation_page::TypedOperationResultLane;', 'use semio_framework_actor::typed_operation_page::{TypedOperationDocumentPublication,TypedOperationResultLane};');
replace(native,'    pub fn encode_ack(token: TypedOperationResultToken) -> Vec<u8> {', `    /// 🧾️ Reads success metadata without changing the existing raw non-success outcome.
    pub fn terminal_document_publication(&self)->Result<Option<TypedOperationDocumentPublication>,&'static str>{
        if self.lane!=TypedOperationResultLane::Terminal.renderer_tag()||self.bytes().first()!=Some(&0xff){return Ok(None)}
        TypedOperationDocumentPublication::decode(self.bytes()).map(Some).ok_or("invalid typed-operation terminal publication")
    }

    pub fn encode_ack(token: TypedOperationResultToken) -> Vec<u8> {`);
replace(runner,'                        typed_results.push(page);','                        page.terminal_document_publication().map_err(str::to_string)?;\n                        typed_results.push(page);');
const fixture=path.relative(path.dirname(native),actor+'/🧪️tests/one.bin').split(path.sep).join('/');
let s=edits.get(native);s+=`\n#[cfg(test)]\nmod terminal_publication_fixture {\n    use super::*;\n    #[test]\n    fn terminal_packet_reads_shared_fixture_and_preserves_non_success(){\n        let token=TypedOperationResultToken{receiver:7,operation:11,generation:13,sequence:4,attempt:0};\n        let bytes=include_bytes!("${fixture}");\n        let mut packet=TypedOperationResultPage::PAGE_MAGIC.to_vec();\n        packet.extend_from_slice(&token.receiver.to_le_bytes());packet.extend_from_slice(&token.operation.to_le_bytes());packet.extend_from_slice(&token.generation.to_le_bytes());packet.extend_from_slice(&token.sequence.to_le_bytes());packet.push(token.attempt);packet.push(10);packet.extend_from_slice(&(bytes.len() as u32).to_le_bytes());packet.extend_from_slice(bytes);\n        let page=TypedOperationResultPage::decode_guest_message(&packet).unwrap();\n        assert_eq!(page.terminal_document_publication().unwrap(),Some(TypedOperationDocumentPublication::One{sequence:3,attempt:1}));\n        let cancelled=TypedOperationResultPage::try_copy_from(token,10,b"cancelled").unwrap();\n        assert_eq!(cancelled.terminal_document_publication().unwrap(),None);\n        let fault=TypedOperationResultPage::try_copy_from(token,11,b"fault").unwrap();\n        assert_eq!(fault.terminal_document_publication().unwrap(),None);\n        let invalid=TypedOperationResultPage::try_copy_from(token,10,&bytes[..bytes.len()-1]).unwrap();\n        assert!(invalid.terminal_document_publication().is_err());\n    }\n}\n`;edits.set(native,s);
const test=actor+'/🧪️tests/terminal-publication.test.ts';
edits.set(test,`import { readFileSync } from "node:fs";\nimport { describe, expect, it } from "vitest";\nimport { decodeTerminalPublication } from "../terminal-publication.ts";\ndescribe("terminal document publication fixtures", () => {\n  for (const [file, expected] of [["none.bin", {kind:"none"}], ["one.bin", {kind:"one",sequence:3,attempt:1}], ["multiple.bin", {kind:"multiple"}]] as const) {\n    it(file, () => expect(decodeTerminalPublication(readFileSync(new URL(file, import.meta.url)))).toEqual(expected));\n  }\n  it("rejects malformed tagged bodies while preserving raw outcomes", () => {\n    const one = readFileSync(new URL("one.bin", import.meta.url));\n    expect(decodeTerminalPublication(one.subarray(0, one.length - 1))).toEqual({kind:"invalid"});\n    expect(decodeTerminalPublication(Uint8Array.of(255))).toEqual({kind:"invalid"});\n    expect(decodeTerminalPublication(new TextEncoder().encode("cancelled"))).toBeNull();\n    expect(decodeTerminalPublication(new Uint8Array())).toBeNull();\n  });\n});\n`);
const wgpuTest='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗞️wgpu-typed-operation-reply/🟦️.ts';
const fixtureUrl=path.relative(path.dirname(wgpuTest),actor+'/🧪️tests/one.bin').split(path.sep).join('/');
replace(wgpuTest,'import { describe, expect, it } from "vitest";', 'import { readFileSync } from "node:fs";\nimport { describe, expect, it } from "vitest";');
replace(wgpuTest,'function encodePage(lane: number, payload: string): Uint8Array {\n  const body = new TextEncoder().encode(payload);','function encodePage(lane: number, payload: string | Uint8Array): Uint8Array {\n  const body = typeof payload === "string" ? new TextEncoder().encode(payload) : payload;');
replace(wgpuTest,'  it("declares finite settle, drain and retained-effect authorities", () => {',`  it("acknowledges a valid success fixture and preserves raw terminal and fault outcomes", async () => {
    const fixture = readFileSync(new URL("${fixtureUrl}", import.meta.url));
    const drive = new WgpuTypedOperationDrive(token.receiver);
    await drive.observe([turn([shellMessage(encodePage(lanes.terminalTag, fixture)), shellMessage(encodePage(lanes.terminalTag, "cancelled")), shellMessage(encodePage(11, "fault"))], "idle")]);
    expect(drive.takeAcknowledgements()).toHaveLength(3);
    const bad = new WgpuTypedOperationDrive(token.receiver);
    await expect(bad.observe([turn([shellMessage(encodePage(lanes.terminalTag, fixture.subarray(0, fixture.length - 1)))], "idle")])).rejects.toThrow("invalid-terminal-publication");
    expect(bad.takeAcknowledgements()).toHaveLength(0);
  });

  it("declares finite settle, drain and retained-effect authorities", () => {`);

if(process.argv.includes('--check')){
 const ts=require('typescript'),vm=require('node:vm'),assert=require('node:assert/strict');
 const source=ts.transpileModule(decoder,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022},reportDiagnostics:true});
 if(source.diagnostics?.length)throw Error('TypeScript decoder transpilation failed');
 const module={exports:{}};vm.runInThisContext('(function(exports,module){'+source.outputText+'})')(module.exports,module);
 const decode=module.exports.decodeTerminalPublication,magic=Buffer.from('ff73656d696f2e74797065642d6f7065726174696f6e2d737563636573732e763100','hex');
 const one=Buffer.concat([magic,Buffer.from([1,3,0,0,0,1])]);
 assert.deepEqual(decode(Buffer.concat([magic,Buffer.from([0])])),{kind:'none'});
 assert.deepEqual(decode(one),{kind:'one',sequence:3,attempt:1});
 assert.deepEqual(decode(Buffer.concat([magic,Buffer.from([2])])),{kind:'multiple'});
 assert.deepEqual(decode(one.subarray(0,-1)),{kind:'invalid'});
 assert.equal(decode(Buffer.from('cancelled')),null);
 console.log('TypeScript-transpiled decoder fixture laws OK');
}

if(process.argv.includes('--check')){(async()=>{const Parser=require('web-tree-sitter');await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(require.resolve('tree-sitter-wasms/out/tree-sitter-rust.wasm')));for(const [p,s] of edits){if(p.endsWith('.rs')){const tree=parser.parse(s);if(tree.rootNode.hasError())throw Error('Rust syntax error: '+p+' '+tree.rootNode.toString());console.log('Rust syntax OK '+p)}}console.log('Unique anchors OK '+edits.size+' files')})().catch(e=>{console.error(e);process.exitCode=1});}else{for(const [p,s] of edits)fs.writeFileSync(p,s);console.log([...edits.keys()].join('\n'))}
