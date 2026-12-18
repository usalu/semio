import {test,expect} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {DocumentExecutionTargetLease,parseWindowSelectionCapabilitiesV1} from "../🟦️.ts";
import {documentExecutionTargetLeaseMintToken} from "../../⚙️constants/🟦️.ts";
const schema=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json","utf8"));
const cap=JSON.parse(readFileSync(new URL("./capability.json",import.meta.url),"utf8"));
test("descriptor capabilities are closed, scoped and distinct",()=>{const check=new Ajv({strict:false}).compile(schema.$defs.PackageDescriptorV1.properties.windowSelectionReceipts);expect(check([cap])).toBe(true);expect(parseWindowSelectionCapabilitiesV1([cap])).toEqual([cap]);expect(parseWindowSelectionCapabilitiesV1(undefined)).toEqual([]);for(const row of [[{...cap,version:2}],[{...cap,extra:true}],[cap,cap]]){expect(check(row)).toBe(false);expect(()=>parseWindowSelectionCapabilitiesV1(row)).toThrow();}expect(new Ajv({strict:false}).compile(schema.$defs.PackageDescriptorV1.properties.pickerCustodyReceipts)([cap])).toBe(true)});
test("descriptor claims without the exact live verified child never negotiate",()=>{const fields={surface:{appId:cap.appId}} as any;const lease=new DocumentExecutionTargetLease(documentExecutionTargetLeaseMintToken,fields,"https://example.test",new Uint8Array(),new Uint8Array());const child={} as any;expect(lease.browserActorWindowSelectionNegotiated(child,cap.appId,cap.windowKindId,cap.actionId)).toBe(false);expect(lease.browserActorPickerCustodyNegotiated(child,cap.appId,cap.windowKindId,cap.actionId)).toBe(false);lease.drop();expect(lease.browserActorWindowSelectionNegotiated(child,cap.appId,cap.windowKindId,cap.actionId)).toBe(false)});
