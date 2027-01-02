import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
const root = resolve(import.meta.dir, "🗑️generated/picker-stage/tree");
const load = (name: string) => import(pathToFileURL(resolve(root, name)).href);
const parser = await load("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts");
const { verifyBrowserActorPickerCustodyV1 } = await import("../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts");
const loan = (await load("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🧬️schema/🧫️fixture.json")).default;
const schema = (await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json")).default;
const owner = { scope: {spaceId:"s",documentId:loan.loan.documentId}, verifiedSurfaceId:"surface", appChannelVersion:29, activationGeneration:"12",instanceId:0,surfaceRevision:1,actionSequence:9 };
const origin = {activationGeneration:"12",actionSequence:4,instanceId:0,documentId:loan.loan.documentId,surfaceId:"surface",appId:"app",windowKindId:"world",windowId:"world-1",actionId:"open"};
const entry = {effectIndex:0,issued:loan,origin,publishedAvailable:true};
const result = {kind:"browser-actor-action-result",...owner,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[[1]],historyPatches:[],pickerCustody:[entry]};
const effect = {requestFileOpen:{args:{originalMedia:loan}}};
const parse = parser.parseBrowserActorActionResultV1;
const ajv = new Ajv({strict:true});ajv.addSchema(schema);const validates = ajv.getSchema(schema.$id+"#/definitions/result")!;

test("staged parser accepts only an explicit boolean capability",()=>{
 for(const value of [true,false]) { const x={...result,pickerCustody:[{...entry,publishedAvailable:value}]};expect(validates(x)).toBe(true);expect(parse(x).pickerCustody[0].publishedAvailable).toBe(value); }
 for(const value of [undefined,null,0,"false",{},[]]) {const x={...result,pickerCustody:[{...entry,publishedAvailable:value}]};expect(validates(x)).toBe(false);expect(()=>parse(x)).toThrow();}
 const {publishedAvailable:_,...missing}=entry;expect(()=>parse({...result,pickerCustody:[missing]})).toThrow();expect(validates({...result,pickerCustody:[missing]})).toBe(false);
});
test("custody parser bounds owner, sequence, effect and loan, publication checks exact occurrence",()=>{
 const accepted=parse(result);expect(()=>verifyBrowserActorPickerCustodyV1(accepted,[effect] as any)).not.toThrow();
 for(const changed of [{activationGeneration:"13"},{instanceId:1},{documentId:"elsewhere"},{surfaceId:"elsewhere"},{actionSequence:0},{actionSequence:10}]) expect(()=>parse({...result,pickerCustody:[{...entry,origin:{...origin,...changed}}]})).toThrow();
 expect(()=>parse({...result,pickerCustody:[{...entry,effectIndex:1}]})).toThrow();
 expect(()=>parse({...result,pickerCustody:[{...entry,issued:{...loan,loan:{...loan.loan,documentId:"elsewhere"}}}]})).toThrow();
 expect(()=>verifyBrowserActorPickerCustodyV1(accepted,[{requestFileOpen:{args:{originalMedia:{...loan,loan:{...loan.loan,baseRevision:"f".repeat(64)}}}}}] as any)).toThrow("picker-custody.loan-mismatch");
 expect(()=>verifyBrowserActorPickerCustodyV1(accepted,[{other:{}}] as any)).toThrow("picker-custody.effect-mismatch");
});
