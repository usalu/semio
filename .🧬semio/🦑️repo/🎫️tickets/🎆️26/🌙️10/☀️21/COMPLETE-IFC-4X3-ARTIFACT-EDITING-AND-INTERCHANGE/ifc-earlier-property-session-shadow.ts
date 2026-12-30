import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {plugin} from "bun";
import {readFileSync} from "node:fs";
export const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts");
const epoch=readFileSync(path,"utf8"),epochHash=createHash("sha256").update(epoch).digest("hex");
if(epochHash!=="fc1b5cd0c180d3682ac11640d1d32cd691bb8401da35350dc1205be2f96f4941")throw Error("epoch preimage changed");
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("property session anchor: "+before.slice(0,100));return s.replace(before,after);};
const gate=resolve(import.meta.dirname,"ifc-earlier-property-gate.ts"),query=resolve(import.meta.dirname,"ifc-earlier-property-query.ts");
let source=`import {EarlierPropertySessionGate} from ${JSON.stringify(gate)};\nimport type {PropertyQueryResult} from ${JSON.stringify(query)};\n`+epoch;
source=replace(source,'  | { kind: "spatial"; revision: string };','  | { kind: "spatial"; revision: string }\n  | {kind:"properties";revision:string;product:bigint;requestId:string};');
source=replace(source,'  | { kind: "spatial"; index: SpatialIndex }','  | { kind: "spatial"; index: SpatialIndex }\n  | PropertyQueryResult');
const start=source.indexOf("export class EditionSession {"),end=source.indexOf("\nexport interface IfcProbeControl",start);
if(start<0||end<0)throw Error("property session class anchor");
let body=source.slice(start,end);
body=replace(body,'  #state: EditionEditState | undefined;','  #state: EditionEditState | undefined;\n  readonly #operations=new EarlierPropertySessionGate(256);');
body=body.replaceAll("this.close();","this.#closeWorker();");
body=replace(body,'  close(): void {\n    const worker = this.#worker;','  close(): void { this.#operations.cancelAll(); this.#closeWorker(); }\n\n  #closeWorker(): void {\n    const worker = this.#worker;');
body=replace(body,'  async open(control: IfcIoControl): Promise<EditionPreview> {','  open(control: IfcIoControl): Promise<EditionPreview> { return this.#ordered(control,c=>this.#open(c)); }\n  async #open(control: IfcIoControl): Promise<EditionPreview> {');
body=replace(body,'  async edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> {','  edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> { const captured={...edit}; return this.#ordered(control,c=>this.#edit(captured,c)); }\n  async #edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> {');
body=replace(body,'  async readSpatial(control: IfcIoControl): Promise<SpatialIndex> {','  readSpatial(control: IfcIoControl): Promise<SpatialIndex> { return this.#ordered(control,c=>this.#readSpatial(c)); }\n  async #readSpatial(control: IfcIoControl): Promise<SpatialIndex> {');
body=replace(body,'  async save(control: IfcIoControl): Promise<Blob> {','  save(control: IfcIoControl): Promise<Blob> { return this.#ordered(control,c=>this.#save(c)); }\n  async #save(control: IfcIoControl): Promise<Blob> {');
body=replace(body,'  async #resume(control: IfcIoControl): Promise<void> {',`  #ordered<T>(control:IfcIoControl,task:(control:IfcIoControl)=>Promise<T>):Promise<T> {
    const signal=control.signal??new AbortController().signal;
    return this.#operations.run(signal,owned=>task({...control,signal:owned}));
  }
  readProperties(product:bigint,requestId:string,control:IfcIoControl):Promise<PropertyQueryResult> {
    if(typeof product!=="bigint"||product<=0n||product>18446744073709551615n||typeof requestId!=="string"||!requestId)return Promise.reject(Error("IFC property request invalid"));
    return this.#ordered(control,async owned=>{
      await this.#resume(owned);
      const revision=this.#state!.revision;
      const response=await this.#request({kind:"properties",revision,product,requestId},owned);
      owned.signal?.throwIfAborted();
      if(response.kind!=="properties"||response.revision!==revision||response.product!==product||response.requestId!==requestId||response.truncated!==false)throw Error("IFC property response changed");
      return response;
    });
  }
  async #resume(control: IfcIoControl): Promise<void> {`);
source=source.slice(0,start)+body+source.slice(end);
export {source};
export const postimage=createHash("sha256").update(source).digest("hex");
export function register():void {plugin({name:"earlier-property-session-shadow",setup(build){build.onLoad({filter:/edition\.ts$/},args=>args.path===path?{contents:source,loader:"ts"}:undefined);}});}
