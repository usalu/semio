import {createHash} from "node:crypto";
import {dirname,relative,resolve,sep} from "node:path";
import {readFileSync} from "node:fs";
const planPath=resolve(import.meta.dirname,"\u{1f5d1}\uFE0Fgenerated/ifc-earlier-property-final-plan.json"),planBytes=readFileSync(planPath);if(createHash("sha256").update(planBytes).digest("hex")!=="60809af688dbae728dc0244c21b89633b5c2930623ef698fbd6a08a924ac43f2")throw Error("R158 plan changed");
const installed=JSON.parse(planBytes.toString("utf8")).files as {file:string;after:string}[],queryUpdates=new Map<string,string>();for(const row of installed){const file=resolve(row.file),text=readFileSync(file,"utf8");if(createHash("sha256").update(text).digest("hex")!==row.after)throw Error("R158 source changed: "+row.file);queryUpdates.set(file,text);}const queryPlan=installed.map(row=>({file:row.file,before:row.after}));
import {updates as mutationUpdates,core,proto} from "./ifc-earlier-private-label-shadow.ts";
import {source as boundedCore} from "./ifc-earlier-private-label-bounded-shadow.ts";
const h=(s:string)=>createHash("sha256").update(s).digest("hex"),replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("composition anchor: "+a.slice(0,100));return s.replace(a,b);};
const updates=new Map(queryUpdates),session=resolve(proto,"edition.ts"),worker=resolve(proto,"edition-worker.ts");
for(const [file,mutation] of mutationUpdates){
 if(file===core){updates.set(file,boundedCore);continue;}
 if(file.endsWith("/name-owner.ts")){
  let combined=mutation;
  const is4=file.includes("/4\uFE0F\u20E34/"),cls=is4?"Ifc4":"Ifc2x3",prefix=is4?"ifc4":"ifc2x3",doc=is4?"captured":"captured.document",header=is4?"captured.header":"captured.document.header";
  const eligibility=` async checkPrivateLabel(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,progress:(phase:string,work:number,limit:number)=>void){this.#check(revision);const captured=this.#snapshot,graph=Object.assign(new ${cls}GeometryGraph(${doc}),{header:()=>${header}});const proof=await provePrivateLabel(graph,{attributes:${prefix}AttributeDeclarations,subtype:${prefix}IsSubtype,selectAccepts:${prefix}SelectAccepts,resolveType:${prefix}ResolveType},{...request,revision},()=>this.revision,new AbortController().signal,()=>hostContinuations.yieldContinuation(),progress.bind(null,"edition-label-proof"));this.#check(revision);if(this.#snapshot!==captured)throw Error("ifc.label.stale");return {kind:"property-eligibility" as const,revision,requestId,...request,value:proof.value,eligible:true as const};}\n`;
  combined=replace(combined," get canUndo():boolean",eligibility+" get canUndo():boolean");
  combined=replace(combined,'if(original.length>1_000_000)throw Error("ifc.label.limit");','if(original.length>131072)throw Error("ifc.label.capacity");');
  updates.set(file,combined);continue;
 }
 if(file===worker){
  const relativeCore=relative(dirname(file),core).split(sep).join("/");
  let s=`import {IFC_LABEL_MAX_CODE_UNITS,validateLabelPayload} from ${JSON.stringify(relativeCore.startsWith(".")?relativeCore:"./"+relativeCore)};\n`+mutation;
  s=replace(s,'throw Error("ifc.label.input");const encoded=writeIfcStepValue','throw Error("ifc.label.input");if(edit.value.length>IFC_LABEL_MAX_CODE_UNITS)throw Error("ifc.label.length");validateLabelPayload({value:edit.value});const encoded=writeIfcStepValue');
  s=replace(s,'    setName(revision: string, id: bigint, value: string | null): EditionChange;','    checkPrivateLabel(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,progress:(phase:string,work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"property-eligibility"}>>;\n    setName(revision: string, id: bigint, value: string | null): EditionChange;');
  s=replace(s,'    if (data.kind === "properties") {','    if (data.kind === "property-eligibility") {\n      const {revision,requestId,product,set,relation,property}=data;if(typeof requestId!=="string"||!requestId||requestId.length>128)throw Error("ifc.label.input");\n      const result=await editor.owner.checkPrivateLabel(revision,{product,set,relation,property},requestId,progress);worker.postMessage(result);\n    } else if (data.kind === "properties") {');
  updates.set(file,s);continue;
 }
 if(file===session){
  let s=queryUpdates.get(file);if(!s)throw Error("query session absent");const relativeCore=relative(dirname(file),core).split(sep).join("/");s=`import {IFC4_LABEL_MAX_CODE_UNITS,IFC_LABEL_MAX_CODE_UNITS} from ${JSON.stringify(relativeCore.startsWith(".")?relativeCore:"./"+relativeCore)};\n`+s;
  s=replace(s,'  | {kind:"properties";revision:string;product:bigint;requestId:string};','  | {kind:"properties";revision:string;product:bigint;requestId:string}\n  | {kind:"property-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint};');
  s=replace(s,'  | PropertyQueryResult','  | PropertyQueryResult\n  | {kind:"property-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:string;eligible:true}');
  s=replace(s,'export type EditionEdit = ','export type EditionEdit = {kind:"setPrivateLabel";product:bigint;set:bigint;relation:bigint;property:bigint;value:string} | ');
  s=replace(s,'export type EditionChange = ','export type EditionChange = {kind:"property";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:string} | ');
  s=replace(s,'  edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> { const captured={...edit}; return this.#ordered(control,c=>this.#edit(captured,c)); }','  edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> { if(edit.kind==="setPrivateLabel")return Promise.reject(Error("ifc.label.revision-required")); const captured={...edit}; return this.#ordered(control,c=>this.#edit(captured,c)); }\n  editPropertyAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"setPrivateLabel"}>,control:IfcIoControl):Promise<EditionChange> { if(typeof revision!=="string"||!revision||edit.kind!=="setPrivateLabel"||typeof edit.value!=="string")return Promise.reject(Error("ifc.label.input"));if(edit.value.length>(this.#edition==="IFC4"?IFC4_LABEL_MAX_CODE_UNITS:IFC_LABEL_MAX_CODE_UNITS))return Promise.reject(Error("ifc.label.length"));const captured={...edit};return this.#ordered(control,c=>this.#edit(captured,c,revision)); }');
  s=replace(s,'  async #edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> {','  async #edit(edit: EditionEdit, control: IfcIoControl, expectedRevision?:string): Promise<EditionChange> {');
  s=replace(s,'    const response = await this.#request({ kind: "edit", revision: this.#state!.revision, edit }, control);','    if(expectedRevision!==undefined&&this.#state!.revision!==expectedRevision)throw Error("ifc.label.stale");\n    const response = await this.#request({ kind: "edit", revision: this.#state!.revision, edit }, control);');
  s=replace(s,'    this.#edits.push(edit);','    if(edit.kind==="setPrivateLabel"){const change=response.change;if(!("kind" in change)||change.kind!=="property"||change.id!==edit.property||change.property!==edit.property||change.product!==edit.product||change.set!==edit.set||change.relation!==edit.relation||change.value!==edit.value){this.#closeWorker();throw Error("ifc.label.acknowledgement");}}\n    this.#edits.push(edit);');
  s=replace(s,'  readProperties(product:bigint,requestId:string,control:IfcIoControl):Promise<PropertyQueryResult> {',`  checkPrivateLabel(revision:string,address:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,control:IfcIoControl){
    const captured={product:address.product,set:address.set,relation:address.relation,property:address.property};if(typeof revision!=="string"||!revision||typeof requestId!=="string"||!requestId||requestId.length>128)return Promise.reject(Error("ifc.label.input"));
    return this.#ordered(control,async owned=>{await this.#resume(owned);if(this.#state!.revision!==revision)throw Error("ifc.label.stale");const response=await this.#request({kind:"property-eligibility",revision,requestId,...captured},owned);owned.signal?.throwIfAborted();if(response.kind!=="property-eligibility"||!response.eligible||response.revision!==revision||response.requestId!==requestId||response.product!==captured.product||response.set!==captured.set||response.relation!==captured.relation||response.property!==captured.property||typeof response.value!=="string")throw Error("ifc.label.stale");return response;});
  }
  readProperties(product:bigint,requestId:string,control:IfcIoControl):Promise<PropertyQueryResult> {`);
  updates.set(file,s);continue;
 }
 if(file.endsWith("/draft-replay.ts")){
  let s=replace(mutation,'    const command = commandRecord(raw), size = Object.keys(command).length;','    const command = commandRecord(raw), keys=Reflect.ownKeys(command), descriptors=Object.getOwnPropertyDescriptors(command);if(keys.some(key=>typeof key!=="string"||!("value" in descriptors[key]!)||!descriptors[key]!.enumerable))throw invalidCommand();const size=keys.length;');
  s=replace(s,'[command.product, command.set, command.relation, command.property].every(id => typeof id === "bigint" && id > 0n)','[command.product, command.set, command.relation, command.property].every(id => typeof id === "bigint" && id > 0n && id <= 18446744073709551615n) && new Set([command.product,command.set,command.relation,command.property]).size===4');
  updates.set(file,s);continue;
 }
 updates.set(file,mutation);
}
const virtual=new Set([...updates.keys()].filter(file=>!queryPlan.some(row=>resolve(row.file)===file&&row.before!==null)&&!mutationUpdates.has(file)));
virtual.add(core);
export {updates,virtual};
export const identity=[...updates].map(([file,text])=>({file:relative(process.cwd(),file).split(sep).join("/"),sha256:h(text)})).sort((a,b)=>a.file.localeCompare(b.file));
export const digest=h(JSON.stringify(identity));
const escaped=[...updates.keys()].filter(file=>!virtual.has(file)).map(file=>Array.from(file,ch=>"\^$.*+?()[]{}|".includes(ch)?String.fromCharCode(92)+ch:ch).join(""));
export const plugin={name:"composed-property-worker",setup(builder:any){builder.onResolve({filter:/(?:private_label|earlier_property_query|earlier-property-gate|earlier-property-panel)\.ts$/u},(args:any)=>{if(!args.importer||!args.path.startsWith("."))return;const file=resolve(dirname(args.importer),args.path);if(virtual.has(file))return {path:file,namespace:"property-virtual"};});builder.onLoad({filter:/.*/u,namespace:"property-virtual"},(args:any)=>({contents:updates.get(args.path),loader:"ts",resolveDir:dirname(args.path)}));builder.onLoad({filter:new RegExp("^(?:"+escaped.join("|")+")$","u")},(args:any)=>({contents:updates.get(resolve(args.path))!,loader:"ts",resolveDir:dirname(args.path)}));}};
