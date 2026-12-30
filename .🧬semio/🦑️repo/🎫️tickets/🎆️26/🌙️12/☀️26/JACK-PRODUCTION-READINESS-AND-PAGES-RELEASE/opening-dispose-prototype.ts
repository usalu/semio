import assert from "node:assert/strict";

/** 🧪️ Applies a test-only pre-adoption cancellation sketch to the exact generated worker source. */
export function preAdoptionDisposePrototypeV1(source:string):string{
 const one=(from:string,to:string)=>{assert.equal(source.split(from).length,2,"prototype anchor must be unique");source=source.replace(from,()=>to)};
 one('const coreModuleHolder = (actorId, activationGeneration) =>', 'const pendingOpenings = new Map();\nconst coreModuleHolder = (actorId, activationGeneration) =>');
 one('function actorCoreModules(actorId, activationGeneration, seeds, memoryBytes) {','function actorCoreModules(actorId, activationGeneration, seeds, memoryBytes, adoption) {');
 one('  return async (url) => {\n    const module = await coreModules.acquire(holder, url, seeded.get(url), memoryBytes ?? null);','  return async (url) => {\n    if (!adoption.open) throw new Error("original-bootstrap.activation-acquisition-unavailable");\n    const module = await coreModules.acquire(holder, url, seeded.get(url), memoryBytes ?? null);\n    if (!adoption.open) { coreModules.release(holder); throw new Error("original-bootstrap.activation-acquisition-unavailable"); }');
 one('  activatingActors.add(actorId);\n  adoption.accepted = true;','  activatingActors.add(actorId);\n  pendingOpenings.set(actorId, { generation: activationGeneration, adoption });\n  adoption.accepted = true;');
 one('actorCoreModules(actorId, activationGeneration, seeds, memoryBytes), component, guestTrace)','actorCoreModules(actorId, activationGeneration, seeds, memoryBytes, adoption), component, guestTrace)');
 one('    activatingActors.delete(actorId);','    activatingActors.delete(actorId);\n    if (pendingOpenings.get(actorId)?.adoption === adoption) pendingOpenings.delete(actorId);');
 one('  if (kind === "dispose") {\n    const actor = actors.get(msg.actorId);','  if (kind === "dispose") {\n    const opening = pendingOpenings.get(msg.actorId);\n    if (opening && opening.generation === msg.activationGeneration && !opening.adoption.adopted) {\n      if (opening.adoption.open) { opening.adoption.open = false; coreModules.release(coreModuleHolder(msg.actorId, msg.activationGeneration)); }\n      return;\n    }\n    const actor = actors.get(msg.actorId);');
 return source;
}
