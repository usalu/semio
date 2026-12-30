import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),out=join(generated,"opening-worker");
const directory="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,newText:string){
 assert.equal(text.split(anchor).length,2,"Opening retirement anchor changed: "+anchor);
 return text.replace(anchor,()=>newText);
}
const workerPath=directory+"/🔌️actor-loading-and-replies/🟦️.ts",handlerPath=directory+"/📨️message-handler/🟦️.ts",statePath=directory+"/🎬️actor-state-and-lanes/🟦️.ts";
const workerBase=await readFile(join(generated,"core-steady","worker.ts"),"utf8");
assert.equal(hash(workerBase),"e6e122c6b94b8c180d393d6880b34f4d0b624e21413b392067a4ba3ec0ab669a");
let worker=workerBase;
const stateBase=await readFile(join(root,statePath),"utf8");
const state=replace(stateBase,"const activatingActors = new Set();","const activatingActors = new Map();");
const handlerBase=await readFile(join(root,handlerPath),"utf8");
let handler=handlerBase;

worker=replace(worker,"function actorCoreModules(actorId, activationGeneration, seeds, memoryBytes) {",`function cancelledOpeningError() {
  return Object.assign(new Error("actor-close.activation-cancelled"), { refusedTurn: true });
}

function releaseOpeningCore(actorId, opening) {
  if (opening.coreReleased) return;
  opening.coreReleased = true;
  coreModules.release(coreModuleHolder(actorId, opening.generation));
}

function postUnadoptedOpening(actorId, activationGeneration, requestId, originalAdmission) {
  if (typeof originalAdmission?.operation !== "bigint" || typeof originalAdmission?.generation !== "bigint") return;
  self.postMessage({ kind: "original-activation-unadopted", requestId, actorId, activationGeneration, operation: originalAdmission.operation, generation: originalAdmission.generation });
}

async function retireOpening(actorId, opening) {
  if (opening.closing) return;
  if (!opening.entry) {
    if (opening.loadingFailed) {
      const { operation, generation } = opening.originalAdmission;
      self.postMessage({ kind: "original-source-close", actorId, activationGeneration: opening.generation, operation, generation, sourceClosed: false, ...(opening.attempt === undefined ? {} : { closeAttempt: opening.attempt }) });
    }
    return;
  }
  opening.closing = true;
  try { await closeOriginalActor(actorId, opening.generation, opening.attempt); }
  finally { opening.closing = false; }
}

async function disposeOpening(actorId, opening, attempt) {
  if (attempt !== undefined && (!Number.isSafeInteger(attempt) || attempt < 1)) return;
  if (opening.closing || (opening.attempt !== undefined && (attempt === undefined || attempt <= opening.attempt))) return;
  opening.attempt = attempt;
  opening.cancelled = true;
  opening.adoption.open = false;
  if (opening.adoption.adopted) {
    await retireOpening(actorId, opening);
    return;
  }
  activatingActors.delete(actorId);
  releaseOpeningCore(actorId, opening);
  opening.adoption.replied = true;
  replyError(opening.adoption.requestId, cancelledOpeningError());
  postUnadoptedOpening(actorId, opening.generation, opening.adoption.requestId, opening.originalAdmission);
}

function actorCoreModules(actorId, activationGeneration, seeds, memoryBytes, opening) {`);
worker=replace(worker,`  return async (url) => {
    const module = await coreModules.acquire(holder, url, seeded.get(url), memoryBytes ?? null);
    self.postMessage({ kind: "core-module", actorId, activationGeneration, url, module });`,`  return async (url) => {
    if (opening.cancelled && !opening.adoption.adopted) throw cancelledOpeningError();
    const module = await coreModules.acquire(holder, url, seeded.get(url), memoryBytes ?? null);
    if (opening.cancelled && !opening.adoption.adopted) throw cancelledOpeningError();
    self.postMessage({ kind: "core-module", actorId, activationGeneration, url, module });`);
worker=replace(worker,`  activatingActors.add(actorId);
  adoption.accepted = true;`,`  const opening = { generation: activationGeneration, originalAdmission, adoption, attempt: undefined, cancelled: false, coreReleased: false, closing: false, entry: null, loadingFailed: false };
  activatingActors.set(actorId, opening);
  adoption.accepted = true;`);
worker=replace(worker,`    await armGuestRuntimeDiagnostics();
    const bridge = await import(/* @vite-ignore */ moduleUrl);
    faultPhase = "instantiate";`,`    await armGuestRuntimeDiagnostics();
    if (opening.cancelled) throw cancelledOpeningError();
    const bridge = await import(/* @vite-ignore */ moduleUrl);
    if (opening.cancelled) throw cancelledOpeningError();
    faultPhase = "instantiate";`);
worker=replace(worker,"actorCoreModules(actorId, activationGeneration, seeds, memoryBytes), component, guestTrace);","actorCoreModules(actorId, activationGeneration, seeds, memoryBytes, opening), component, guestTrace);");
worker=replace(worker,`    faultPhase = "actor-ready";
    postBeat("actor-ready");
    const entry = { api, moduleUrl, component, activationGeneration, pendingAssets: [] };
    actors.set(actorId, entry);
    return entry;
  } catch (failure) {
    coreModules.release(coreModuleHolder(actorId, activationGeneration));
    throw failure;
  } finally {
    adoption.open = false;
    activatingActors.delete(actorId);
  }
}`,`    const entry = { api, moduleUrl, component, activationGeneration, pendingAssets: [] };
    if (opening.cancelled) {
      opening.entry = entry;
      await retireOpening(actorId, opening);
      throw cancelledOpeningError();
    }
    faultPhase = "actor-ready";
    postBeat("actor-ready");
    actors.set(actorId, entry);
    activatingActors.delete(actorId);
    return entry;
  } catch (failure) {
    if (!adoption.adopted) {
      if (activatingActors.get(actorId) === opening) activatingActors.delete(actorId);
      releaseOpeningCore(actorId, opening);
    } else if (!opening.entry) {
      opening.loadingFailed = true;
      if (opening.cancelled) await retireOpening(actorId, opening);
    }
    throw failure;
  } finally {
    adoption.open = false;
  }
}`);
worker=replace(worker,`async function closeOriginalActor(actorId, activationGeneration) {
  const actor = actors.get(actorId);`,`async function closeOriginalActor(actorId, activationGeneration, closeAttempt) {
  const opening = activatingActors.get(actorId);
  const actor = actors.get(actorId) ?? (opening?.generation === activationGeneration ? opening.entry : null);`);
worker=replace(worker,`    if (actors.get(actorId) === actor) { actors.delete(actorId); grantedBudgets.delete(actorId); }
    coreModules.release(coreModuleHolder(actorId, activationGeneration));
  }
  self.postMessage({ kind: "original-source-close", actorId, activationGeneration, ...closed });`,`    if (actors.get(actorId) === actor) { actors.delete(actorId); grantedBudgets.delete(actorId); }
    if (opening?.entry === actor) {
      activatingActors.delete(actorId);
      releaseOpeningCore(actorId, opening);
    } else coreModules.release(coreModuleHolder(actorId, activationGeneration));
  }
  self.postMessage({ kind: "original-source-close", actorId, activationGeneration, ...closed, ...(closeAttempt === undefined ? {} : { closeAttempt }) });`);
handler=replace(handler,`  if (kind === "dispose") {
    const actor = actors.get(msg.actorId);`,`  if (kind === "dispose") {
    const opening = activatingActors.get(msg.actorId);
    if (opening?.generation === msg.activationGeneration) {
      await disposeOpening(msg.actorId, opening, msg.closeAttempt);
      return;
    }
    if (msg.closeAttempt !== undefined && (!Number.isSafeInteger(msg.closeAttempt) || msg.closeAttempt < 1)) return;
    const actor = actors.get(msg.actorId);`);
handler=replace(handler,"await closeOriginalActor(msg.actorId, msg.activationGeneration);","await closeOriginalActor(msg.actorId, msg.activationGeneration, msg.closeAttempt);");
handler=replace(handler,"adoption = { accepted: false, adopted: false, open: true };","adoption = { accepted: false, adopted: false, open: true, requestId, replied: false };");
handler=replace(handler,`  } catch (error) {
    // 🩺️ Reported on BOTH channels`,`  } catch (error) {
    if (kind === "activate" && adoption?.replied) return;
    // 🩺️ Reported on BOTH channels`);
handler=replace(handler,`    if (kind === "activate" && adoption && !adoption.adopted && typeof msg.originalAdmission?.operation === "bigint" && typeof msg.originalAdmission?.generation === "bigint") {
      self.postMessage({ kind: "original-activation-unadopted", requestId, actorId, activationGeneration: msg.activationGeneration, operation: msg.originalAdmission.operation, generation: msg.originalAdmission.generation });
    }`,`    if (kind === "activate" && adoption && !adoption.adopted) postUnadoptedOpening(actorId, msg.activationGeneration, requestId, msg.originalAdmission);`);

await mkdir(out);
const entries=[];
for(const [path,file,base,body] of [[workerPath,"worker.ts",workerBase,worker],[handlerPath,"handler.ts",handlerBase,handler],[statePath,"state.ts",stateBase,state]] as const){
 const target=join(out,file);
 assert(target.length<=256);
 await writeFile(target,body,{flag:"wx"});
 entries.push({path,file,base:hash(base),after:hash(body)});
}
const source=JSON.stringify({schema:"semio.jack.opening-worker/v1",requires:"pw",entries},null,2)+"\n";
await writeFile(join(out,"inventory.json"),source,{flag:"wx"});
console.log(JSON.stringify({entries:entries.length,inventorySha256:hash(source)}));
