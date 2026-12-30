#!/usr/bin/env repo
import { createIssuedResourceControlV1 } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🖍️ Draw example twins plus the publication-authority law: every dispatchable route is declared once, in every place the framework joins. */
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { runOwnedCommand } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { proveDrawPublicationAuthority } from "./🧪️publication-authority/🟦️.ts";
import Ajv from "ajv";
import { runCmd } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runRepoScriptMain } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
const executedTests=new Set<string>();
/** 🧪️ Runs bun test entries and remembers every TypeScript test file so the strict typecheck gate covers exactly what is executed. */
function runTests(command:string,args:string[]):void {
  for (const arg of args) {
    if (!arg.endsWith(".ts")) continue;
    if (!existsSync(arg)) throw new Error(`Draw test entry does not exist: ${arg}`);
    executedTests.add(arg);
  }
  runCmd(command,args);
}
/** 🔎️ Strict checking for the owned path raster pipeline, its framework consumers and every test file executed since the last check. */
function typecheckPathRaster(repoRoot:string,raster:string|null,ownedSources:string[]=[]):void {
  const tests=[...executedTests];executedTests.clear();
  const roots=[...(raster===null?[]:[join(raster, "🟦️.ts")]),...ownedSources,...tests];
  if(roots.length) runCmd(process.execPath, [join(repoRoot, "node_modules/typescript/bin/tsc"), "--noEmit", "--strict", "--target", "ESNext", "--module", "ESNext", "--moduleResolution", "bundler", "--allowImportingTsExtensions", "--resolveJsonModule", "--esModuleInterop", "--skipLibCheck", ...roots], {cwd:repoRoot});
}

/** 🌐️ Official pinned Unicode inputs produce reviewable immutable first-party shaping records. */
async function provisionUnicodeShapeTables(repoRoot:string):Promise<void>{
 const version="16.0.0",base=`https://www.unicode.org/Public/${version}/ucd/`,root=join(repoRoot,"🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/📦️data"),files=["ReadMe.txt","UnicodeData.txt","PropertyValueAliases.txt","DerivedNormalizationProps.txt","DerivedCoreProperties.txt","PropList.txt","Scripts.txt","BidiBrackets.txt","BidiMirroring.txt","extracted/DerivedBidiClass.txt","extracted/DerivedJoiningType.txt","auxiliary/GraphemeBreakProperty.txt","emoji/emoji-data.txt"];
 const inputs=new Map<string,string>(),sources:{file:string;url:string;sha256:string;bytes:number}[]=[];
 const previousFile=Bun.file(join(root,"🔣️provenance.json")),previous=await previousFile.exists()?await previousFile.json()as{sources:typeof sources}:null;
 for(const file of [...files,"License.txt"]){const name=file.replaceAll("/","-"),path=join(root,"📥️sources",name),url=file==="License.txt"?"https://www.unicode.org/license.txt":base+file,existing=Bun.file(path);let bytes:Uint8Array;if(await existing.exists())bytes=new Uint8Array(await existing.arrayBuffer());else{const response=await fetch(url,{signal:AbortSignal.timeout(120000)});if(!response.ok)throw new Error(`Unicode input refused ${response.status}: ${url}`);bytes=new Uint8Array(await response.arrayBuffer());await Bun.write(path,bytes);}const sha256=new Bun.CryptoHasher("sha256").update(bytes).digest("hex"),record=previous?.sources.find(row=>row.file===name);if(record&&record.sha256!==sha256)throw new Error(`Pinned Unicode source changed: ${name}`);inputs.set(file,new TextDecoder().decode(bytes));sources.push({file:name,url,sha256,bytes:bytes.length});}
 if(!inputs.get("ReadMe.txt")!.includes("Version 16.0.0"))throw new Error("Pinned Unicode version authority mismatch");
 const categories=["Cn","Lu","Ll","Lt","Lm","Lo","Mn","Mc","Me","Nd","Nl","No","Pc","Pd","Ps","Pe","Pi","Pf","Po","Sm","Sc","Sk","So","Zs","Zl","Zp","Cc","Cf","Cs","Co"],bidiClasses=["L","R","AL","EN","ES","ET","AN","CS","NSM","BN","B","S","WS","ON","LRE","LRO","RLE","RLO","PDF","LRI","RLI","FSI","PDI"],joiningTypes=["U","R","D","C","L","T"],graphemeClasses=["Other","CR","LF","Control","Extend","ZWJ","Regional_Indicator","Prepend","SpacingMark","L","V","T","LV","LVT"];
 const maximum=0x110000,ccc=new Uint8Array(maximum),category=new Uint8Array(maximum),bidi=new Uint8Array(maximum),joining=new Uint8Array(maximum),grapheme=new Uint8Array(maximum),flags=new Uint8Array(maximum),scripts=new Uint32Array(maximum),scriptAliases=new Map<string,string>(),bidiAliases=new Map<string,string>(),joiningAliases=new Map<string,string>();scripts.fill(0x5a7a7a7a);
 const lines=(file:string)=>inputs.get(file)!.split(/\r?\n/).map(line=>line.split("#")[0]!.trim()).filter(Boolean).map(line=>line.split(";").map(word=>word.trim()));
 for(const row of lines("PropertyValueAliases.txt")){if(row[0]==="sc")for(const alias of row.slice(1))scriptAliases.set(alias,row[1]!);if(row[0]==="bc")for(const alias of row.slice(1))bidiAliases.set(alias,row[1]!);if(row[0]==="jt")for(const alias of row.slice(1))joiningAliases.set(alias,row[1]!);}
 const index=(values:string[],name:string)=>{const at=values.indexOf(name);if(at<0)throw new Error(`Unknown Unicode property ${name}`);return at;},range=(span:string):readonly[number,number]=>{const words=span.split("..");return[parseInt(words[0]!,16),parseInt(words[1]??words[0]!,16)];};
 const decompositions:{code:number;values:number[];compatibility:boolean}[]=[];let first:number|null=null;
 for(const row of lines("UnicodeData.txt")){const code=parseInt(row[0]!,16);if(row[1]!.endsWith(", First>")){first=code;continue;}const from=first??code;first=null;ccc.fill(Number(row[3]),from,code+1);category.fill(index(categories,row[2]!),from,code+1);bidi.fill(index(bidiClasses,row[4]!),from,code+1);if(row[5]){const compatibility=row[5]!.startsWith("<"),text=row[5]!.replace(/^<[^>]+>\s*/,"");decompositions.push({code,values:text.split(" ").map(word=>parseInt(word,16)),compatibility});}}
 const apply=(file:string,target:Uint8Array,values:string[],aliases?:Map<string,string>)=>{for(const raw of inputs.get(file)!.split(/\r?\n/)){const at=raw.indexOf("@missing:");if(at<0)continue;const row=raw.slice(at+9).split(";").map(word=>word.trim()),[from,to]=range(row[0]!);target.fill(index(values,aliases?.get(row[1]!)??row[1]!),from,to+1);}for(const row of lines(file)){const[from,to]=range(row[0]!);target.fill(index(values,aliases?.get(row[1]!)??row[1]!),from,to+1);}};
 apply("extracted/DerivedBidiClass.txt",bidi,bidiClasses,bidiAliases);apply("extracted/DerivedJoiningType.txt",joining,joiningTypes,joiningAliases);apply("auxiliary/GraphemeBreakProperty.txt",grapheme,graphemeClasses);
 const bit=(file:string,property:string,value:number)=>{for(const row of lines(file)){if(row[1]!==property)continue;const[from,to]=range(row[0]!);for(let code=from;code<=to;code++)flags[code]!|=value;}};
 bit("DerivedCoreProperties.txt","Default_Ignorable_Code_Point",1);bit("emoji/emoji-data.txt","Extended_Pictographic",2);bit("DerivedNormalizationProps.txt","Full_Composition_Exclusion",4);bit("PropList.txt","Variation_Selector",8);for(const row of lines("DerivedCoreProperties.txt")){if(row[1]!=="InCB")continue;const value=row[2]==="Consonant"?16:row[2]==="Extend"?32:row[2]==="Linker"?64:0;if(!value)throw new Error("Unsupported Indic conjunct property");const[from,to]=range(row[0]!);for(let code=from;code<=to;code++)flags[code]!|=value;}
 for(const row of lines("Scripts.txt")){const[from,to]=range(row[0]!),tag=scriptAliases.get(row[1]!);if(!tag||tag.length!==4)throw new Error(`Unicode script alias missing ${row[1]}`);const value=tag.charCodeAt(0)*16777216+tag.charCodeAt(1)*65536+tag.charCodeAt(2)*256+tag.charCodeAt(3);scripts.fill(value,from,to+1);}
 const ranges:number[][]=[];let start=0;const same=(a:number,b:number)=>ccc[a]===ccc[b]&&category[a]===category[b]&&bidi[a]===bidi[b]&&joining[a]===joining[b]&&grapheme[a]===grapheme[b]&&flags[a]===flags[b]&&scripts[a]===scripts[b];
 for(let code=1;code<=maximum;code++){if(code<maximum&&same(start,code))continue;ranges.push([start,code-1,ccc[start]!,category[start]!,bidi[start]!,joining[start]!,grapheme[start]!,flags[start]!,scripts[start]!]);start=code;}
 const compositions=decompositions.filter(row=>!row.compatibility&&row.values.length===2&&!(flags[row.code]!&4)).map(row=>[row.values[0]!,row.values[1]!,row.code]).sort((a,b)=>a[0]!-b[0]!||a[1]!-b[1]!);const scalars=decompositions.flatMap(row=>row.values),mirrors=lines("BidiMirroring.txt").map(row=>[parseInt(row[0]!,16),parseInt(row[1]!,16)]),brackets=lines("BidiBrackets.txt").map(row=>[parseInt(row[0]!,16),parseInt(row[1]!,16),row[2]==="o"?1:2]);
 const rangeOffset=64,decompositionOffset=rangeOffset+ranges.length*24,compositionOffset=decompositionOffset+decompositions.length*16,scalarOffset=compositionOffset+compositions.length*12,mirrorOffset=scalarOffset+scalars.length*4,bracketOffset=mirrorOffset+mirrors.length*8,byteLength=bracketOffset+brackets.length*12,bytes=new Uint8Array(byteLength),view=new DataView(bytes.buffer),word=(at:number,value:number)=>view.setUint32(at,value,false);
 [0x55434450,0x00100000,ranges.length,rangeOffset,decompositions.length,decompositionOffset,compositions.length,compositionOffset,scalars.length,scalarOffset,mirrors.length,mirrorOffset,brackets.length,bracketOffset,byteLength,0].forEach((value,index)=>word(index*4,value));
 ranges.forEach((row,index)=>{const at=rangeOffset+index*24;word(at,row[0]!);word(at+4,row[1]!);for(let field=2;field<8;field++)bytes[at+6+field]=row[field]!;word(at+16,row[8]!);});let scalarAt=0;decompositions.forEach((row,index)=>{const at=decompositionOffset+index*16;word(at,row.code);word(at+4,scalarAt);word(at+8,row.values.length);word(at+12,Number(row.compatibility));scalarAt+=row.values.length;});compositions.forEach((row,index)=>row.forEach((value,field)=>word(compositionOffset+index*12+field*4,value)));scalars.forEach((value,index)=>word(scalarOffset+index*4,value));mirrors.forEach((row,index)=>row.forEach((value,field)=>word(mirrorOffset+index*8+field*4,value)));brackets.forEach((row,index)=>row.forEach((value,field)=>word(bracketOffset+index*12+field*4,value)));
 const provenance={version,byteOrder:"big-endian",headerBytes:64,rangeBytes:24,decompositionBytes:16,compositionBytes:12,sources,categories,bidiClasses,joiningTypes,graphemeClasses};const schema=await Bun.file(join(root,"../🧬️schema/🔣️.json")).json();if(!new Ajv({strict:true}).compile(schema)(provenance))throw new Error("Unicode provenance schema refused");await Bun.write(join(root,"🔣️provenance.json"),JSON.stringify(provenance,null,2)+"\n");const split=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength).getUint32(20);await Bun.write(join(root,"🏷️properties","🔢️properties.bin"),bytes.subarray(0,split));await Bun.write(join(root,"🔁️mappings","🔢️mappings.bin"),bytes.subarray(split));
}
class TestScript extends BundleScript {
  async run(segments:string[]): Promise<void> {
    await this.execute(segments);
    typecheckPathRaster(this.repoRoot,null);
  }
  private async execute(segments:string[]): Promise<void> {
    const subset = join(this.repoRoot, "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any");
    if(segments.length===0||(segments.length===1&&segments[0]==="admission")){
      await runOwnedCommand(process.execPath,["test","--timeout","45000",join(subset,"🧬️schema/✅️validation/🧪️tests.ts")],this.repoRoot,"draw:source-admission",45000,{env:process.env,signal:this.invocation.control.signal});
      if(segments.length)return;
    }
    runTests(process.execPath,["test",join(subset,"🚪️io/📝️text/🔺️diff/🧪️tests/🔬️unit/🟦️.ts")]);
    const raster=join(subset,"🧬️schema/🧮️geometry/📷️raster");
    const sceneRaster=join(subset,"🧬️schema/🎬️scene/📷️raster");
    const scenePrepare=join(subset,"🧬️schema/🎬️scene/📋️prepare");
    const sceneBooleans=join(subset,"🧬️schema/🎬️scene/🔀️booleans");
    const sceneTrace=join(subset,"🧬️schema/🎬️scene/🔍️trace");
    const sceneRetire=join(subset,"🧬️schema/🎬️scene/🧹️retire");
    const sceneIdentity=join(subset,"🧬️schema/🎬️scene/🪪️identity");
    const sceneView=join(subset,"🧬️schema/🎬️scene/👁️view");
    const scenePaint=join(subset,"🧬️schema/🎬️scene/🎨️paint");
    const scenePicking=join(scenePaint,"📋️prepare/🎯️query");
    const selectionStatus=join(subset,"✏️editor/🧮️status");
    if(segments.length) {
      if(segments.length===1&&segments[0]==="io-descriptors") {await (await import(join(subset,"🚪️io/🧪️tests/🔬️descriptor-parity/🟦️.ts"))).testArtifactIoDescriptorParity();typecheckPathRaster(this.repoRoot,join(subset,"🚪️io"),[join(subset,"🚪️io/🧪️tests/🔬️descriptor-parity/🟦️.ts")]);return;}
      if(segments.length===2&&segments[0]==="font-shape"&&segments[1]==="unicode") {await provisionUnicodeShapeTables(this.repoRoot);return;}
      if(segments.length===1&&segments[0]==="owned-export") {const writer=join(subset,"🚪️io/📤️export/📦️owned");runTests(process.execPath,["test","--timeout","120000",join(writer,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,join(writer,"🧪️tests"));return;}
      if(segments.length===1&&segments[0]==="scene-text") {const text=join(subset,"🧬️schema/🎬️scene/🔤️text");runTests(process.execPath,["test","--timeout","120000",join(text,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,text,[join(subset,"🧬️schema/🎬️scene/📋️prepare/🟦️.ts")]);return;}
      if(segments.length===1&&segments[0]==="font-shape") {const shape=join(this.repoRoot,"🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape");runTests(process.execPath,["test","--timeout","120000",join(shape,"🧪️tests/🟦️.ts"),join(shape,"🌐️unicode/🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,shape,[join(shape,"🌐️unicode/🟦️.ts")]);return;}
      if(segments.length===1&&segments[0]==="font-outline") {const font=join(this.repoRoot,"🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font");runTests(process.execPath,["test",join(font,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,font,[join(font,"🧵️outline/🟦️.ts"),join(font,"🤝️kerning/🟦️.ts"),join(font,"🧵️run/🟦️.ts"),join(font,"📇️catalog/🟦️.ts")]);return;}
      if(segments.length===1&&segments[0]==="pdf-write") {const writer=join(subset,"🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write");runTests(process.execPath,["test","--timeout","120000",join(writer,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,writer);return;}
      if(segments.length===1&&segments[0]==="svg-write") {const writer=join(subset,"🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write");runTests(process.execPath,["test",join(writer,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,writer);return;}
      if(segments.length===1&&segments[0]==="png-export") {const exported=join(subset,"✏️editor/🎮️commands/📤️export-document");runTests(process.execPath,["test",join(exported,"🧪️tests/🔬️unit/🟦️.ts")]);typecheckPathRaster(this.repoRoot,exported);return;}
      if(segments.length===1&&segments[0]==="image-import") {const imported=join(subset,"✏️editor/🎮️commands/📥️import-image");runTests(process.execPath,["test",join(imported,"🧪️tests/🔬️unit/🟦️.ts"),join(imported,"🧵️publication/🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,imported,[join(imported,"🧵️publication/🟦️.ts"),join(imported,"🧵️publication/🧪️tests/🟦️.ts")]);return;}
      if(segments.length===1&&segments[0]==="shape-coordinates") {
        const coordinates=join(subset,"🧬️schema/🔷️shape/✏️coordinates");
        runTests(process.execPath,["test",join(coordinates,"🧪️tests/🔬️unit/🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,coordinates);
        return;
      }
      if(segments.length===1&&segments[0]==="concurrent-edits") {
        const tests=join(subset,"✏️editor/🧪️tests/🔬️concurrent-edits");
        runTests(process.execPath,["test",join(tests,"🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,tests);
        return;
      }
      if(segments.length===1&&segments[0]==="selection-actions") {
        const actions=join(subset,"✏️editor/📌️panels/🔍️properties/🎬️actions");
        runTests(process.execPath,["test",join(actions,"🧪️tests/🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,actions);
        return;
      }
      if(segments.length===1&&segments[0]==="field-history") {
        const patch=join(subset,"✏️editor/🎮️commands/🩹️patch-layer");
        runTests(process.execPath,["test",join(patch,"🧪️tests/🔬️unit/🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,patch);
        return;
      }
      if(segments.length===1&&segments[0]==="affine-rendering") {
        const affine=join(this.repoRoot,"🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/↗️affine");
        runTests(process.execPath,["test",join(affine,"🧪️tests/🔬️unit/🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,affine);
        return;
      }
      if(segments.length===1&&segments[0]==="path-editing") {
        const editing=join(subset,"🧬️schema/🧮️geometry/✏️editing");
        runTests(process.execPath,["test",join(editing,"🧪️tests/🔬️unit/🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,editing);
        return;
      }
      if(segments.length===1&&segments[0]==="clipboard"){
        const clipboard=join(subset,"✏️editor/📋️clipboard");
        runTests(process.execPath,["test",join(clipboard,"🧪️tests/🔬️unit/🟦️.ts"),join(subset,"✏️editor/🎮️commands/🔀️combine-boolean/🧪️tests/🔬️unit/🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,clipboard);
        return;
      }
      if(segments.length===1&&segments[0]==="scene-placement"){
        const placement=join(subset,"🧬️schema/🎬️scene/📍️placement");
        runTests(process.execPath,["test","--timeout","120000",join(placement,"🧪️tests/🔬️unit/🟦️.ts")]);
        typecheckPathRaster(this.repoRoot,placement,[join(scenePrepare,"🟦️.ts")]);
        return;
      }      if(segments.length===1&&segments[0]==="image-host"){runTests(process.execPath,["test","--timeout","120000",join(subset,"../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/📋️native-owner/🟦️.ts")]);return;}
      if(segments.length!==1||!['path-raster','scene-raster','scene-paint','scene-picking','selection-status','image-output'].includes(segments[0]!)) throw new Error("Unknown Draw test selection "+segments.join(" "));
      const selected=segments[0]==='image-output'?join(subset,'🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any'):segments[0]==='scene-raster'?sceneRaster:segments[0]==='scene-paint'?scenePaint:segments[0]==='scene-picking'?scenePicking:segments[0]==='selection-status'?selectionStatus:raster;
      runTests(process.execPath,["test","--timeout","120000",join(selected,"🧪️tests/🔬️unit/🟦️.ts"),...(selected===scenePaint?[join(scenePaint,"📋️prepare/🧪️tests/🔬️unit/🟦️.ts")]:[]),...(selected===sceneRaster?[join(sceneRaster,"🧪️tests/🔬️unit/🖼️images/🟦️.ts"),join(sceneRaster,"🧪️tests/🔬️unit/🖼️assets/🟦️.ts"),join(scenePrepare,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneBooleans,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneTrace,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneRetire,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneIdentity,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneView,"🧪️tests/🔬️unit/🟦️.ts")]:[])]);
      typecheckPathRaster(this.repoRoot,selected,selected===scenePaint?[join(scenePaint,"📋️prepare/🟦️.ts")]:selected===sceneRaster?[join(subset,"🧬️schema/🖼️picture-pixels/🟦️.ts"),join(scenePrepare,"🟦️.ts"),join(sceneBooleans,"🟦️.ts"),join(sceneTrace,"🟦️.ts"),join(sceneRetire,"🟦️.ts"),join(sceneIdentity,"🟦️.ts"),join(sceneIdentity,"🚦️admission/🟦️.ts"),join(sceneView,"🟦️.ts"),join(scenePaint,"🟦️.ts"),join(scenePaint,"📋️prepare/🟦️.ts"),join(scenePaint,"📋️prepare/🎯️query/🟦️.ts")]:[]);
      return;
    }
    await (await import(join(subset,"🚪️io/🧪️tests/🔬️descriptor-parity/🟦️.ts"))).testArtifactIoDescriptorParity();typecheckPathRaster(this.repoRoot,join(subset,"🚪️io"),[join(subset,"🚪️io/🧪️tests/🔬️descriptor-parity/🟦️.ts")]);
    runTests(process.execPath,["test",join(subset,"✏️editor/📋️clipboard/🧪️tests/🔬️unit/🟦️.ts"),join(subset,"✏️editor/🎮️commands/🔀️combine-boolean/🧪️tests/🔬️unit/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,join(subset,"✏️editor/📋️clipboard"));
    const browserLaws=join(this.repoRoot,"✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
    runTests(process.execPath,["test",...["🎯️pick","🎛️commands","🌳️imported-svg","🕹️edit-fixture"].map(name=>join(browserLaws,name+".test.ts"))]);
    const inspectorActions=join(subset,"✏️editor/📌️panels/🔍️properties/🎬️actions");
    runTests(process.execPath,["test",join(inspectorActions,"🧪️tests/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,inspectorActions);
    runTests(process.execPath,["test",join(selectionStatus,"🧪️tests/🔬️unit/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,selectionStatus);
    runTests(process.execPath, ["test","--timeout","120000", join(scenePrepare,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneBooleans,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneTrace,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneRetire,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneIdentity,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneView,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneRaster,"🧪️tests/🔬️unit/🟦️.ts"),join(sceneRaster,"🧪️tests/🔬️unit/🖼️images/🟦️.ts"),join(sceneRaster,"🧪️tests/🔬️unit/🖼️assets/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/📷️raster/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "../🎨️style/🧬️schema/🧬️mutations/🧩️set-group-isolation/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/↗️transform/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🎨️fill/🌀️rule/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🛤️path/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/🎯️picking/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/🎛️handles/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/↗️affine/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "✏️editor/🕹️interaction/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🧬️mutations/🧪️tests/🔬️kinds-catalog/🟦️.ts"), join(subset, "../🎨️style/🧬️schema/🧬️mutations/📝️update-text/🧪️tests/🔬️unit/🟦️.ts"), join(subset,"../🎨️style/🧬️schema/🧬️mutations/🖼️update-image/🧪️tests/🔬️unit/🟦️.ts"), join(subset,"../🔀️transform/🧬️schema/🧬️mutations/🔷️set-shape-coordinate/🧪️tests/🔬️unit/🟦️.ts"), join(subset,"🧬️schema/🔷️shape/✏️coordinates/🧪️tests/🔬️unit/🟦️.ts"),join(subset,"✏️editor/🎮️commands/🩹️patch-layer/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "👁️viewer/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🎚️config/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🧪️tests/🔬️window/🟦️.ts"), join(subset, "✏️editor/🎮️commands/➕️add-layer/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/↔️translation/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🎨️fill/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🖊️stroke/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/🎯️selection/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "✏️editor/🧪️tests/🔬️canvas-tool/🟦️.ts"), join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧪️drag-layers/🟦️.ts"), join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧪️rotate-layers/🟦️.ts"), join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧪️scale-layers/🟦️.ts"), join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧪️drag-path-points/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/✏️editing/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "../🔀️transform/🧬️schema/🧬️mutations/✏️update-path-geometry/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "✏️editor/🎮️commands/🎛️edit-selection/🧪️tests/🔬️unit/🟦️.ts"), join(subset, "🧬️schema/🧮️geometry/🧪️tests/📐️bounds/🟦️.ts"), join(subset, "📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts"), join(subset, "✏️editor/📚️examples/🎬️demo-session/🧪️tests/🧩️example/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,raster,[join(subset,"🧬️schema/🖼️picture-pixels/🟦️.ts"),join(scenePrepare,"🟦️.ts"),join(sceneBooleans,"🟦️.ts"),join(sceneTrace,"🟦️.ts"),join(sceneRetire,"🟦️.ts"),join(sceneIdentity,"🟦️.ts"),join(sceneIdentity,"🚦️admission/🟦️.ts"),join(sceneView,"🟦️.ts"),join(scenePaint,"🟦️.ts"),join(scenePaint,"📋️prepare/🟦️.ts"),join(scenePaint,"📋️prepare/🎯️query/🟦️.ts"),join(sceneRaster,"🟦️.ts"),join(subset,"🧬️schema/🟦️.ts"),join(subset,"🧬️schema/🧮️geometry/🎯️picking/🎨️paint/🟦️.ts"),join(subset,"🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts"),join(subset,"../🔀️transform/🧬️schema/🧬️mutations/✏️update-path-geometry/🦠️mutation/🟦️.ts"),join(subset,"../🎨️style/🧬️schema/🧬️mutations/🖼️update-image/🦠️mutation/🟦️.ts"),join(subset,"../🔀️transform/🧬️schema/🧬️mutations/🔷️set-shape-coordinate/🦠️mutation/🟦️.ts"),join(subset,"✏️editor/🎮️commands/🩹️patch-layer/🟦️.ts")]);
    runTests(process.execPath,["test",join(subset,"✏️editor/🎮️commands/📥️import-image/🧪️tests/🔬️unit/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,join(subset,"✏️editor/🎮️commands/📥️import-image"));
    const placement=join(subset,"🧬️schema/🎬️scene/📍️placement");
    runTests(process.execPath,["test","--timeout","120000",join(placement,"🧪️tests/🔬️unit/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,placement);    const exported=join(subset,"✏️editor/🎮️commands/📤️export-document");
    runTests(process.execPath,["test",join(exported,"🧪️tests/🔬️unit/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,exported);
    const pdfWriter=join(subset,"🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write");runTests(process.execPath,["test","--timeout","120000",join(pdfWriter,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,pdfWriter);
    const svgWriter=join(subset,"🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write");
    runTests(process.execPath,["test",join(svgWriter,"🧪️tests/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,svgWriter);
    const font=join(this.repoRoot,"🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font"),sceneText=join(subset,"🧬️schema/🎬️scene/🔤️text");
    runTests(process.execPath,["test","--timeout","120000",join(font,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,font,[join(font,"🧵️outline/🟦️.ts"),join(font,"🤝️kerning/🟦️.ts"),join(font,"🧵️run/🟦️.ts"),join(font,"📇️catalog/🟦️.ts")]);
    runTests(process.execPath,["test","--timeout","120000",join(sceneText,"🧪️tests/🟦️.ts")]);typecheckPathRaster(this.repoRoot,sceneText,[join(scenePrepare,"🟦️.ts")]);
    const affine=join(this.repoRoot,"🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/↗️affine");
    runTests(process.execPath,["test",join(affine,"🧪️tests/🔬️unit/🟦️.ts")]);
    typecheckPathRaster(this.repoRoot,affine);
    runTests(process.execPath, ["test", join(subset, "✏️editor/📬️completion/🎟️close/🧪️tests/🟦️.ts")]);
    await proveDrawPublicationAuthority(this.root, subset);
  }
}
class PublicationAuthorityAuditScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("publication-authority-audit accepts no arguments");
    await proveDrawPublicationAuthority(this.root, resolve(this.root, "../../🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"));
  }
}
class UtilityActionPolicyScript extends BundleScript {
  async run(segments:string[]):Promise<void>{if(segments.length)throw new Error("utility-action-policy accepts no arguments");await runOwnedCommand(process.execPath,["test",resolve(this.root,"../../🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪛️utilities/🎬️actions/🧪️tests/🟦️.ts")],this.repoRoot,"draw-utility-action-policy",45000,{env:process.env});}
}
/** 🌍️ Runs the real served guest journey within the repository cancellation boundary. */
class BrowserAcceptanceScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { repoCacheDirectory } = await import("@semio-tech/process/execution");
    const oracle = segments.length === 1 && segments[0] === "oracle";
    const release = segments[0] === "release";
    const args = release ? segments.slice(1) : segments;
    if (release) {
      const pin = args.indexOf("--release-version");
      if (pin < 0 || !/^[a-f0-9]{64}$/u.test(args[pin + 1] ?? "")) throw new Error("Draw release acceptance requires --release-version with the staged manifest version");
      if (!args.includes("--blank-start")) args.push("--blank-start");
    }
    const test = oracle ? "🔮️check.mjs" : release ? "🧭️journeys.mjs" : "🟦️.mjs";
    const timeoutMs = (oracle ? 5 : 15) * 60_000;
    const control = createIssuedResourceControlV1(this.invocation, "draw-browser-acceptance", timeoutMs);
    await runOwnedCommand(process.execPath, [resolve(this.root, "../../🧪️tests/🌐️browser", test), ...(oracle ? [] : args)], this.repoRoot, "draw-browser-acceptance", timeoutMs, { control, signal: control.signal, env: { ...process.env, PLAYWRIGHT_BROWSERS_PATH: process.env.PLAYWRIGHT_BROWSERS_PATH ?? repoCacheDirectory(this.repoRoot, "tools", "ms-playwright") } });
  }
}
const router = new ScriptRouter(import.meta.dir).register("test", TestScript).register("publication-authority-audit", PublicationAuthorityAuditScript).register("utility-action-policy",UtilityActionPolicyScript).register("browser-acceptance", BrowserAcceptanceScript);
await runRepoScriptMain(router, import.meta.url, { defaultCommand: "test" });
