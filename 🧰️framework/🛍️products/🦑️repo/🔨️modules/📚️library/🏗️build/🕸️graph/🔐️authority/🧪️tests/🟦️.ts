import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {sep} from "node:path";
import {buildGraphProducerAuthorityV1, captureGraphImplementationV1, graphAdmissionFormatHashV1, loadedGraphImplementationRowsV1} from "../🟦️.ts";
import {decodeAuthorityObservationsV1} from "../../../👁️observation/🔢️row-table/🟨️.mjs";
import schema from "../../../🧬️schema/📥️authority.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const Ajv = createRequire(process.cwd() + "/package.json")("ajv").default;
const accepts = new Ajv({strict:false}).compile(schema);
const digest = createHash("sha256").update("{}").digest("hex");
const module = {implementation:digest,publication:digest};

test("graph receipt references agree with the producer reader and Ajv", () => {
 for (const row of fixture.rows) {
  const receipt = {version:4,module,membership:digest,graph:digest,observations:row.observations};
  expect(buildGraphProducerAuthorityV1(receipt,module), row.id).toBe(accepts(receipt));
  const accepted = () => decodeAuthorityObservationsV1(row.observations,schema.definitions.ObservationKind.enum);
  if (row.valid) expect(accepted, row.id).not.toThrow();
  else expect(accepted, row.id).toThrow("closed-indexed-authority-observations-required");
 }
});

test("graph admission policies enter loaded implementation identity and preserve fact format",()=>{
 const files=loadedGraphImplementationRowsV1.map(row=>row.path);
 const hash=(path:string)=>createHash("sha256").update(path).digest("hex");
 const implementation=(edited?:string)=>captureGraphImplementationV1(files,path=>({sha256:hash(path+(path===edited?"|edited":"")),size:path.length,mtimeMs:0})).implementation;
 for(const name of fixture.implementationPolicies){
  const file=files.find(path=>path.split(sep).join("/").endsWith("/"+name));
  expect(file,name).toBeDefined();
  expect(implementation(file)).not.toBe(implementation());
  expect(graphAdmissionFormatHashV1(path=>hash(path+(path===file?"|edited":"")))).toBe(graphAdmissionFormatHashV1(hash));
 }
});
