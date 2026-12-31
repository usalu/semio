import { expect, test } from "bun:test";
import Ajv from "ajv";
import corpus from "./ifc-hub-observation-cases.json";
import schema from "./ifc-hub-observation-cases.schema.json";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json";
import { virtualHubObservationCutV1, evaluateObservationCaseV1, inspectSelectionCandidateV1 } from "./ifc-hub-observation-cut";

test("virtual resolver retains auth checks and excludes direct ledger issuance", async () => {
  const source=await Bun.file("🌎️hub/🏗️bootstrap/🔑️access-grants/🦀️.rs").text();
  const cut=virtualHubObservationCutV1(source);
  for(const name of ["authenticate_document_socket_subject","subject.revalidate","get_document_descriptor","get_active_artifact_checkpoint","catalog.resolve_document_open","head_seq","catalog_current.retain","authority.validate"]) expect(cut).toContain(name);
  for(const name of ["document_open_plans.issue","socket_grants.issue","expose_once"]) expect(cut).not.toContain(name);
  expect(()=>virtualHubObservationCutV1(source.replace("state.document_open_plans.issue(authority, issued_at_ms, expires_at_ms).map(DirectoryJson).map_err(document_open_plan_exchange_error)","changed"))).toThrow();
});

test("language-neutral custody vectors reject stale, foreign or retired observations", async () => {
  for(const row of corpus.cases) expect(await evaluateObservationCaseV1(row)).toBe(row.accept);
});

test("corpus is accepted by independent JSON Schema validation", () => {
  const ajv=new Ajv();
  expect(ajv.validate(schema,corpus)).toBe(true);
  expect(ajv.validate(schema,{...corpus,extra:"capability"})).toBe(false);
});

test("retirement across transport suppresses a previously valid selection", async () => {
  const lease=structuredClone(fixture.manifest), cp=lease.checkpoint.baselineFrontier, principal={};
  const owner={spaceId:lease.scope.spaceId,documentId:lease.scope.documentId,clientInstanceId:"client",verifiedSurfaceId:lease.surface.surfaceId,activationGeneration:"1",surfaceKey:"body",surfaceRevision:1};
  const frontier={document_id:cp.documentId,head_edit_ordinal:cp.headEditOrdinal,head_edit_id:cp.headEditId,last_commit_seq:cp.lastCommitSeq,chain_hash:cp.chainHash};
  const gate=Promise.withResolvers<void>(), entered=Promise.withResolvers<void>();
  let live=true;
  const pending=inspectSelectionCandidateV1({owner,principal,lease:lease as never,frontier,signal:new AbortController().signal,current:()=>live,async read(){entered.resolve();await gate.promise;return {owner,principal,target:lease as never};}});
  await entered.promise;live=false;gate.resolve();
  await expect(pending).rejects.toThrow("observation.retired");
});

test("cancellation completes even if injected transport ignores the signal", async () => {
  const lease=structuredClone(fixture.manifest), cp=lease.checkpoint.baselineFrontier, principal={}, cancel=new AbortController();
  const owner={spaceId:lease.scope.spaceId,documentId:lease.scope.documentId,clientInstanceId:"client",verifiedSurfaceId:lease.surface.surfaceId,activationGeneration:"1",surfaceKey:"body",surfaceRevision:1};
  const frontier={document_id:cp.documentId,head_edit_ordinal:cp.headEditOrdinal,head_edit_id:cp.headEditId,last_commit_seq:cp.lastCommitSeq,chain_hash:cp.chainHash};
  const entered=Promise.withResolvers<void>();
  const pending=inspectSelectionCandidateV1({owner,principal,lease:lease as never,frontier,signal:cancel.signal,current:()=>true,read:()=>{entered.resolve();return new Promise(()=>{});}});
  await entered.promise; cancel.abort(Error("cancelled"));
  expect(await Promise.race([pending.catch(()=>true),Bun.sleep(100).then(()=>false)])).toBe(true);
});
