import { expect, test } from "bun:test";
import { verifyUpgradeProofV1 } from "./upgrade-proof.mjs";
test("refuses missing, changed and failed two-cohort evidence", () => {
 const pin = "a".repeat(64), asset = { path: "/old/a", sha256: pin, bytes: 16, rangeSha256: pin };
 const checks = ["previous release asset cached", "the drawing changes a stored document", "wall on the first deployment", "the page is the second deployment", "previous asset range is available from the union host", "candidate worker retains both release cohorts", "previous asset remains in the release cache", "cached range did not reach the host", "cached previous asset range survives the update", "the original wall identities and axes survive the update", "drawing goes on", "and is kept over a reload", "the original wall identities and axes survive reload", "no notice after the reload", "no refused request", "no error"].map(name => ({name, pass:true}));
 const cohorts = ["committed", "current"].map(cohort => ({cohort, oldReleaseSha256:pin, results:["en", "de"].map(language => ({language, asset, checks}))}));
 const proof = {schema:"bim-pages-upgrade-proof/v1", candidateSha256:pin, releaseSha256:pin, baselineSha256:pin, suiteSha256:pin, cohorts};
 const expected = {candidateSha256:pin, releaseSha256:pin, baselineSha256:pin, suiteSha256:pin, cohorts:cohorts.map(({cohort,oldReleaseSha256})=>({cohort,oldReleaseSha256,asset}))};
 expect(verifyUpgradeProofV1(proof, expected)).toBe(true);
 for (const edit of [(p:any)=>p.cohorts.pop(), (p:any)=>p.cohorts[0].results[0].checks[0].pass=false, (p:any)=>p.cohorts[0].results[0].asset.sha256="b".repeat(64), (p:any)=>p.candidateSha256="b".repeat(64), (p:any)=>p.extra=1, (p:any)=>p.suiteSha256="f".repeat(64), (p:any)=>{delete p.suiteSha256;}, (p:any)=>{p.cohorts[0].results[0].checks=p.cohorts[0].results[0].checks.filter((x:any)=>x.name!=="the original wall identities and axes survive reload");}]) { const copy=structuredClone(proof);edit(copy);expect(()=>verifyUpgradeProofV1(copy,expected)).toThrow(); }
});

import Ajv from "ajv";
import schema from "./upgrade-proof.schema.json";
import vectors from "./upgrade-proof-vectors.json";
test("neutral proof vectors agree with independent JSON Schema validation", () => {
 const validate = new Ajv().compile(schema);
 for (const row of vectors.cases) {
  expect(Boolean(validate(row.proof))).toBe(row.valid);
  let valid = true; try { verifyUpgradeProofV1(row.proof, vectors.expected); } catch { valid = false; }
  expect(valid).toBe(row.valid);
 }
});
