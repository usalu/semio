import assert from "node:assert/strict";

/** 🛂️ Checks the receipt-bound evidence shape before any promotion side effect. */
export function validateV4Evidence(e:any):void {
  const sha=(x:unknown)=>typeof x==="string"&&/^[0-9a-f]{64}$/.test(x);
  const run=(x:unknown)=>typeof x==="string"&&/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(x);
  assert(e&&e.candidate==="clipboard-apng-v4"&&e.port===6196);
  assert(sha(e.receiptSha256)&&sha(e.artifactSha256)&&sha(e.cqReceiptSha256));
  assert(run(e.cqOuterRun)&&run(e.cqInnerRun)&&run(e.browserRun));
  assert(e.cqOuterRun!==e.cqInnerRun&&e.browserRun!==e.cqOuterRun&&e.browserRun!==e.cqInnerRun);
  assert(Array.isArray(e.candidates)&&e.candidates.length===10);
  assert.equal(new Set(e.candidates.map((row:any)=>row.path)).size,10);
  for(const row of e.candidates)assert(typeof row.path==="string"&&row.path.length>0&&sha(row.base)&&sha(row.sha256));
  assert.equal(e.candidates.filter((row:any)=>row.base!==row.sha256).length,5);
  assert(e.nativeCheckPassed===true&&e.browserPassed===true);
  assert(e.cqInputsVerified===true&&e.compilerInputsVerified===true&&e.rawArtifactVerified===true);
  assert(e.browserImportEn===true&&e.browserImportDe===true&&e.browserPasteEn===true&&e.browserPasteDe===true);
  assert(e.browserColorsLayersAndHistory===true&&e.webAssetsVerified===true);
}
