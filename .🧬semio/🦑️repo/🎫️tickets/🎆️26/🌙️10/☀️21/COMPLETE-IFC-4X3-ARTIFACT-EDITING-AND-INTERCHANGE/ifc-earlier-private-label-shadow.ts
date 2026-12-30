import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, relative, resolve, sep } from "node:path";

const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/";
const proto = base + "🔖️4x3/🪆️subsets/✳️any/🧪️prototype/";
const owner4 = base + "4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
const owner2 = base + "🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
const pins: Record<string, string> = {
 [owner4]: "b526988b8437d9ac8a631878d73c9074386e6290f1b9eac794da57951a7c9c43",
 [owner2]: "3f034ec0202fd0f1221f6f103bd3c3375b36a15467d4eaf3d2b53fa386f07900",
 [proto + "edition.ts"]: "de9b34d0741a113eecd56ada59fbe18553a0e2eca60894f0d47aa58261927bc6",
 [proto + "edition-worker.ts"]: "fd6e0482c60f49fe15cb4ff1027022c5ebeb56827b1b7e73b401d224ae93f4df",
 [proto + "edition-source.ts"]: "088cb074856ffefff3b072e291882b695979a9171c938d2226d0caa864a10acc",
 [proto + "source-edits.ts"]: "08681af627ecb8e6348c4ec725fc565d8b8b8dd4da3874681aa461b07ec3e8bb",
 [proto + "draft-replay.ts"]: "b7573e7cad16ac329154d1de90c98dbd8ac9b6c073878d7e9980c5672bc01e13",
};
const core = resolve(base, "../🔎️details/✏️edit/private_label.ts"), coreSource = readFileSync(resolve(import.meta.dirname, "ifc-earlier-private-label-core.ts"), "utf8");
const coreImport = (file: string) => { const name = relative(dirname(resolve(file)), core).split(sep).join("/"); return name.startsWith(".") ? name : "./" + name; };
const updates = new Map<string, string>();
const replace = (s: string, before: string, after: string) => { if (s.split(before).length !== 2) throw Error(`shadow anchor: ${before.slice(0, 100)}`); return s.replace(before, after); };
const propertyType = `type PrivateLabelEvent={kind:"property";product:bigint;set:bigint;relation:bigint;property:bigint;index:number;slot:number;before:string;after:string};\ntype PrivateLabelChange={kind:"property";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:string};\ntype PrivateLabelControl={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};\n`;
function owner(source: string, is4: boolean): string {
 const prefix = is4 ? "ifc4" : "ifc2x3", cls = is4 ? "Ifc4" : "Ifc2x3";
 const graphImport = is4 ? "../🧬️schema/📐️geometry/📖️reader/🟦️.ts" : "../../🧬️schema/📐️geometry/📖️reader/🟦️.ts";
 const graphClass = `${cls}GeometryGraph`, graphArg = is4 ? "this.#snapshot" : "this.#snapshot.document";
 const hasQuery=source.includes("queryEarlierProperties");
 let s = `import { provePrivateLabel, validateLabelPayload } from ${JSON.stringify(coreImport(is4 ? owner4 : owner2))};\n` + (hasQuery ? "" : `import { hostContinuations } from "@semio-tech/framework-async/continuation";\nimport { ${graphClass} } from ${JSON.stringify(graphImport)};\n`) + source;
 s = is4 ? replace(s, "ifc4AttributeDeclarations,ifc4ResolveType,ifc4IsSubtype", "ifc4AttributeDeclarations,ifc4ResolveType,ifc4IsSubtype,ifc4SelectAccepts") : replace(s, "ifc2x3AttributeDeclarations,ifc2x3IsSubtype", "ifc2x3AttributeDeclarations,ifc2x3IsSubtype,ifc2x3SelectAccepts,ifc2x3ResolveType");
 s = replace(s, "type HistoryEvent=NameEvent|HeaderEvent;", propertyType + "type HistoryEvent=NameEvent|HeaderEvent|PrivateLabelEvent;");
 const get = is4 ? "this.#snapshot.entities[event.index]" : "this.#snapshot.document.instances[event.index]?.entities[0]";
 const id = is4 ? "entity?.id" : "this.#snapshot.document.instances[event.index]?.id";
 const name = is4 ? "entity?.name" : "entity?.typeName";
 const args = is4 ? "entity.args" : "entity.arguments";
 const typedKind = is4 ? "typedValue" : "typed";
 const body = is4 ? "current.value.name" : "current.typeName";
 const items = is4 ? "current.value.items" : "current.values";
 const strKind = is4 ? "string" : "str";
 const next = is4 ? '{kind:"typedValue",value:{name:"IFCLABEL",items:[{kind:"string",value:next}]}}' : '{kind:"typed",typeName:"IFCLABEL",values:[{kind:"str",value:next}]}';
 const records = is4 ? "captured.entities" : "captured.document.instances";
 const commit = is4 ? 'const args=entity.args.slice();args[event.slot]=replacement;records[event.index]={...entity,args};this.#snapshot={...captured,entities:records};' : 'const args=entity.arguments.slice();args[event.slot]=replacement;const instance=captured.document.instances[event.index]!;records[event.index]={...instance,entities:[{...entity,arguments:args}]};this.#snapshot={...captured,document:{...captured.document,instances:records}};';
 let methods = `\n async #applyPrivateLabel(event:PrivateLabelEvent,direction:"set"|"undo"|"redo",revision:string):Promise<PrivateLabelChange>{this.#check(revision);const captured=this.#snapshot,entity=${get};if(${id}!==event.property||${name}!=="IFCPROPERTYSINGLEVALUE"${is4 ? "||entity.complex?.length" : "||captured.document.instances[event.index]?.entities.length!==1"})throw Error("ifc.label.owner");const current=${args}[event.slot],undo=direction==="undo";if(!current||current.kind!=="${typedKind}"||${body}!=="IFCLABEL"||${items}.length!==1||${items}[0]?.kind!=="${strKind}"||${items}[0].value!==(undo?event.after:event.before))throw Error("ifc.label.target-changed");const next=undo?event.before:event.after,replacement:${is4 ? "IfcValue" : "Part21Value"}=${next},original=${records};if(original.length>1_000_000)throw Error("ifc.label.limit");const records=new Array<typeof original[number]>(original.length);for(let i=0;i<original.length;i++){records[i]=original[i]!;if((i+1)%256===0){await hostContinuations.yieldContinuation();this.#check(revision);if(this.#snapshot!==captured)throw Error("ifc.label.stale");}}this.#check(revision);if(this.#snapshot!==captured)throw Error("ifc.label.stale");if(direction==="undo"&&this.#undo.at(-1)!==event||direction==="redo"&&this.#redo.at(-1)!==event)throw Error("ifc.label.history");${commit}this.#revision++;if(direction==="set"){this.#undo.push(event);this.#redo=[];}else if(direction==="undo"){this.#undo.pop();this.#redo.push(event);}else{this.#redo.pop();this.#undo.push(event);}return{kind:"property",id:event.property,slot:event.slot,value:next};}\n async setPrivateLabel(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint;value:string}):Promise<PrivateLabelChange>{this.#check(revision);const value=validateLabelPayload({value:request.value},${JSON.stringify(is4 ? "IFC4" : "IFC2X3")}),captured=this.#snapshot,proof=await provePrivateLabel(new ${graphClass}(${graphArg}),{attributes:${prefix}AttributeDeclarations,subtype:${prefix}IsSubtype},{...request,revision},()=>this.revision,new AbortController().signal,()=>hostContinuations.yieldContinuation());this.#check(revision);if(captured!==this.#snapshot)throw Error("ifc.label.stale");const event:PrivateLabelEvent={kind:"property",product:request.product,set:request.set,relation:request.relation,property:request.property,index:proof.index,slot:proof.slot,before:proof.value,after:value};return await this.#applyPrivateLabel(event,"set",revision);}\n async undoControlled(revision:string):Promise<${cls}NameChange|${cls}FileNameChange|PrivateLabelChange>{this.#check(revision);const event=this.#undo.at(-1);return event?.kind==="property"?await this.#applyPrivateLabel(event,"undo",revision):this.undo(revision);}\n async redoControlled(revision:string):Promise<${cls}NameChange|${cls}FileNameChange|PrivateLabelChange>{this.#check(revision);const event=this.#redo.at(-1);return event?.kind==="property"?await this.#applyPrivateLabel(event,"redo",revision):this.redo(revision);}\n`;
 methods = replace(methods, 'direction:"set"|"undo"|"redo",revision:string):Promise', 'direction:"set"|"undo"|"redo",revision:string,control:PrivateLabelControl):Promise');
 methods = replace(methods, 'return{kind:"property",id:event.property,slot:event.slot,value:next};', 'return{kind:"property",id:event.property,product:event.product,set:event.set,relation:event.relation,property:event.property,slot:event.slot,value:next};');
 methods = replace(methods, 'const records=new Array<typeof original[number]>(original.length);', 'control.signal.throwIfAborted();const records=new Array<typeof original[number]>(original.length);');
 methods = replace(methods, 'await hostContinuations.yieldContinuation();this.#check(revision);', 'control.signal.throwIfAborted();control.progress("edition-label-copy",i+1,original.length);await control.yieldControl();control.signal.throwIfAborted();this.#check(revision);');
 methods = replace(methods, '}}this.#check(revision);if(this.#snapshot!==captured)', '}}control.signal.throwIfAborted();this.#check(revision);if(this.#snapshot!==captured)');
 methods = replace(methods, 'property:bigint;value:string}):Promise<PrivateLabelChange>{', 'property:bigint;value:string},control:PrivateLabelControl):Promise<PrivateLabelChange>{');
 methods = replace(methods, 'new AbortController().signal,()=>hostContinuations.yieldContinuation()', 'control.signal,control.yieldControl,(work,limit)=>control.progress("edition-label-proof",work,limit)');
 methods = replace(methods, `{attributes:${prefix}AttributeDeclarations,subtype:${prefix}IsSubtype}`, `{attributes:${prefix}AttributeDeclarations,subtype:${prefix}IsSubtype,selectAccepts:${prefix}SelectAccepts,resolveType:${prefix}ResolveType}`);
 methods = replace(methods, `provePrivateLabel(new ${graphClass}(${graphArg}),`, `provePrivateLabel(Object.assign(new ${graphClass}(${graphArg}),{header:()=>${is4 ? "captured.header" : "captured.document.header"}}),`);
 methods = replace(methods, 'this.#applyPrivateLabel(event,"set",revision)', 'this.#applyPrivateLabel(event,"set",revision,control)');
 for(const action of ["undo","redo"]){methods=replace(methods,`${action}Controlled(revision:string):Promise`,`${action}Controlled(revision:string,control:PrivateLabelControl):Promise`);methods=replace(methods,`this.#applyPrivateLabel(event,"${action}",revision)`,`this.#applyPrivateLabel(event,"${action}",revision,control)`);}
 s = replace(s, " snapshot():", methods + " snapshot():");
 for (const method of ["undo", "redo"]) {
  const old = ` ${method}(revision:string):${cls}NameChange|${cls}FileNameChange{`;
  s = replace(s, old, ` ${method}(revision:string):${cls}NameChange|${cls}FileNameChange|PrivateLabelChange{`);
  const anchor = `if(!event)throw Error("${prefix}.name.no-${method}");`;
  s = replace(s, anchor, anchor + 'if(event.kind==="property")throw Error("ifc.label.controlled");');
 }
 return s;
}
function transform(file: string, s: string): string {
 if (file === owner4 || file === owner2) return owner(s, file === owner4);
 if (file === proto + "edition.ts") {
  s = replace(s, 'export type EditionEdit = ', 'export type EditionEdit = { kind: "setPrivateLabel"; product: bigint; set: bigint; relation: bigint; property: bigint; value: string } | ');
  return replace(s, 'export type EditionChange = ', 'export type EditionChange = { kind: "property"; id: bigint; product: bigint; set: bigint; relation: bigint; property: bigint; slot: number; value: string } | ');
 }
 if (file === proto + "draft-replay.ts") {
  s = `import { validateLabelPayload } from ${JSON.stringify(coreImport(file))};\n` + s;
  return replace(s, '    if (size === 1 && (command.kind === "undo"', '    if (size === 6 && command.kind === "setPrivateLabel" && [command.product, command.set, command.relation, command.property].every(id => typeof id === "bigint" && id > 0n) && typeof command.value === "string") { let value: string; try { value=validateLabelPayload({value:command.value}); } catch { throw invalidCommand(); } return { kind: "setPrivateLabel", product: command.product as bigint, set: command.set as bigint, relation: command.relation as bigint, property: command.property as bigint, value }; }\n    if (size === 1 && (command.kind === "undo"');
 }
 if (file === proto + "edition-source.ts") {
  s = replace(s, 'fileName:string|undefined,source:IfcIoControl={})', 'fileName:string|undefined,source:IfcIoControl={},labels:ReadonlyMap<bigint,{slot:number;value:string}>=new Map())');
  return replace(s, 'const edits=await inspectIfc4x3Source(decoded,{entities,', 'const merged=new Map(entities),typedLabelSlots=new Map<bigint,ReadonlySet<number>>();for(const[id,change]of labels){const row=new Map(merged.get(id));if(row.has(change.slot))throw Error("edition.source-field");row.set(change.slot,{kind:"typedValue",value:{name:"IFCLABEL",items:[{kind:"string",value:change.value}]}});merged.set(id,row);typedLabelSlots.set(id,new Set([change.slot]));}\n  const edits=await inspectIfc4x3Source(decoded,{entities:merged,typedLabelSlots,');
 }
 if (file === proto + "source-edits.ts") {
  s = replace(s, 'type SourcePlan = { entities: SourceSlots;', 'type SourcePlan = { entities: SourceSlots; typedLabelSlots?: ReadonlyMap<bigint, ReadonlySet<number>>;');
  s = replace(s, 'async function sourceValueKind(value: IfcValue, control: IfcIoControl): Promise<"text" | "number" | "coordinates" | "references" | undefined> {', 'async function sourceValueKind(value: IfcValue, control: IfcIoControl, allowLabel = false): Promise<"text" | "number" | "coordinates" | "references" | "typed-label" | undefined> {\n  if(allowLabel && value.kind === "typedValue" && value.value.name === "IFCLABEL" && value.value.items.length === 1 && value.value.items[0]?.kind === "string") return "typed-label";');
  s = replace(s, 'async function inspectArguments(reader: IfcStepReader, requested: ReadonlyMap<number, IfcValue>, output: SourceEdit[]): Promise<boolean> {', 'async function inspectArguments(reader: IfcStepReader, requested: ReadonlyMap<number, IfcValue>, output: SourceEdit[], labels?: ReadonlySet<number>): Promise<boolean> {');
  s = replace(s, '      const replacement = requested.get(index++);', '      const slot = index++, replacement = requested.get(slot);');
  s = replace(s, '        const kind = await sourceValueKind(before, reader.control);\n        if (!kind || kind !== await sourceValueKind(replacement, reader.control)) return false;', '        const allowLabel=labels?.has(slot)??false,kind = await sourceValueKind(before, reader.control, allowLabel);\n        if (!kind || kind !== await sourceValueKind(replacement, reader.control, allowLabel)) return false;');
  return replace(s, 'if (!await inspectArguments(reader, slots, output)) return;', 'if (!await inspectArguments(reader, slots, output, requested.typedLabelSlots?.get(id))) return;');
 }
 if (file === proto + "edition-worker.ts") {
  s = replace(s, 'type Editor = {', 'type PropertyWorkControl={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};\ntype Editor = {');
  s = replace(s, '    setName(revision: string, id: bigint, value: string | null): EditionChange;', '    setPrivateLabel(revision: string, request: Extract<EditionEdit, {kind:"setPrivateLabel"}>, control: PropertyWorkControl): Promise<EditionChange>;\n    setName(revision: string, id: bigint, value: string | null): EditionChange;');
  s = replace(s, '    undo(revision: string): EditionChange;', '    undo(revision: string): EditionChange;\n    undoControlled(revision: string, control: PropertyWorkControl): Promise<EditionChange>;\n    redoControlled(revision: string, control: PropertyWorkControl): Promise<EditionChange>;');
  s = replace(s, 'function change(owner: Editor["owner"], revision: string, edit: EditionEdit): EditionChange {', 'async function change(owner: Editor["owner"], revision: string, edit: EditionEdit): Promise<EditionChange> {\n  const control:PropertyWorkControl={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};\n  if(edit.kind==="setPrivateLabel"){if(Object.keys(edit).length!==6||![edit.product,edit.set,edit.relation,edit.property].every(id=>typeof id==="bigint"&&id>0n)||typeof edit.value!=="string")throw Error("ifc.label.input");const encoded=writeIfcStepValue({kind:"string",value:edit.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.label.exchange-length");return await owner.setPrivateLabel(revision,edit,control);}');
  s = replace(s, '  return edit.kind === "undo" ? owner.undo(revision) : owner.redo(revision);', '  return edit.kind === "undo" ? await owner.undoControlled(revision,control) : await owner.redoControlled(revision,control);');
  s = replace(s, '  const longNameChanges = new Map<bigint, string | null>();', '  const longNameChanges = new Map<bigint, string | null>();\n  const labelChanges = new Map<bigint, {slot:number;value:string}>();');
  s = replace(s, '    if ("kind" in applied) fileNameChange = applied.value;', '    if ("kind" in applied && applied.kind === "property") labelChanges.set(applied.id,{slot:applied.slot,value:applied.value});\n    else if ("kind" in applied) fileNameChange = applied.value;');
  if (s.split('fileNameChange, outputControl)').length !== 3) throw Error('shadow export anchors');
  s = s.replaceAll('fileNameChange, outputControl)', 'fileNameChange, outputControl, labelChanges)');
  s = replace(s, '    const applied = change(opened.owner, opened.owner.revision, edit);', '    const applied = await change(opened.owner, opened.owner.revision, edit);');
  s = replace(s, '    if ("kind" in applied) {\n      fileName = applied.value;', '    if ("kind" in applied && applied.kind === "property") {\n    } else if ("kind" in applied) {\n      fileName = applied.value;');
  return replace(s, '      const applied = change(editor.owner, data.revision, data.edit);', '      const applied = await change(editor.owner, data.revision, data.edit);');
 }
 throw Error("shadow file");
}
for (const [file, pin] of Object.entries(pins)) {
 const source = readFileSync(file, "utf8"); if (createHash("sha256").update(source).digest("hex") !== pin) throw Error(`shadow preimage changed: ${file}`);
 updates.set(resolve(file), transform(file, source));
}
updates.set(core, coreSource);
export { updates, pins, proto, core };
const escaped = [...updates.keys()].map(file => file.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
export const plugin = { name: "earlier-private-label-shadow", setup(builder: any) { builder.onResolve({ filter: /private_label\.ts$/u }, (args: {path:string;importer:string}) => resolve(dirname(args.importer),args.path) === core ? {path:core,namespace:"private-label"} : undefined); builder.onLoad({filter:/.*/u,namespace:"private-label"}, () => ({contents:coreSource,loader:"ts",resolveDir:dirname(core)})); builder.onLoad({ filter: new RegExp(`^(?:${escaped.join("|")})$`, "u") }, ({ path }: {path: string}) => ({ contents: updates.get(resolve(path))!, loader: "ts", resolveDir: dirname(path) })); } };
