import assert from "node:assert/strict";
import { existsSync, lstatSync, readFileSync, readdirSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { withCheckoutSnapshotV1, withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { landBaseProblemsV1, landChangesetV1, landClosureIdentityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { landLiveBytesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";
import { landReplaceOverlayFileV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import { stageCargoIngressV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts";
import { stageLockBatchV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts";

import { readLockCheckpoint } from "./bim-lock-resume";

const generated = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const digest = /^[a-f0-9]{64}$/u;

type SourcePlan = {
  stages: { path: string; before: string | null; after: string | null; bytes: number }[][];
  sourcePrerequisites: Record<string,string>;
  managedLockBases: Record<string,string>;
  deferredWrites: Record<string,{ before: string; after: string }>;
};

function loadPlan(pin: string): SourcePlan {
  const bytes = readFileSync(join(generated,"overlay-batch-plan.json"));
  assert.equal(sha(bytes),pin,"Reviewed release plan changed");
  return JSON.parse(bytes.toString("utf8"));
}

function checkPin(root: string, path: string, expected: string) {
  let actual = "-";
  try { actual = sha(landLiveBytesV1(join(root,path))); }
  catch (error) { if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error; }
  assert.equal(actual,expected,`Frozen release base differs at ${path}`);
}

/** 🪪 Verifies the pinned plan against the staged inputs and one physical base generation. */
export function verifyFrozenLockInputsV1(root: string, inputs: string[], plan: SourcePlan) {
  assert.equal(inputs.length,plan.stages.length,"Unexpected number of staged source parts");
  const stages = inputs.map(directory=>landChangesetV1(directory));
  const closure = landClosureIdentityV1(stages);
  for (const [index,stage] of stages.entries()) {
    assert.equal(stage.stage.closure,closure);
    const rows = new Map(plan.stages[index]!.map(row=>[row.path,row]));
    assert.equal(rows.size,stage.entries.length);
    for (const entry of stage.entries) {
      const row = rows.get(entry.path);
      assert.ok(row,`Unexpected source path ${entry.path}`);
      assert.deepEqual([entry.base,entry.after,stage.bytes.get(entry.path)?.byteLength??0],[row.before,row.after,row.bytes],`Staged source differs at ${entry.path}`);
    }
    assert.deepEqual(landBaseProblemsV1(root,stage),[],`Frozen source bases differ in ${stage.stage.id}`);
  }
  for (const [path,hash] of Object.entries(plan.managedLockBases)) checkPin(root,path,hash);
  for (const [path,hash] of Object.entries(plan.sourcePrerequisites)) checkPin(root,path,hash);
  for (const [path,row] of Object.entries(plan.deferredWrites)) checkPin(root,path,row.before);
  return closure;
}


/** 🧰 Detaches a read-only workspace lock before governed Cargo can update its overlay copy. */
export function prepareFrozenWorkspaceLockV1(overlay: string, args: readonly string[]) {
  const marker = args.indexOf("--manifest-path");
  assert.ok(marker >= 0 && args[marker + 1],"Governed Workspace lock manifest unavailable");
  const physical = realpathSync(overlay);
  const workspace = realpathSync(resolve(overlay,dirname(args[marker + 1]!)));
  const child = relative(physical,workspace);
  assert.ok(child !== ".." && !child.startsWith(".." + sep) && !isAbsolute(child),"Lock write must stay inside the owned overlay");
  const path = join(workspace,"Cargo.lock");
  const current = lstatSync(path,{throwIfNoEntry:false});
  if (!current) return;
  assert.ok(current.isFile() && !current.isSymbolicLink(),"The overlay lock must be a physical file");
  if (!(current.mode & 0o200)) landReplaceOverlayFileV1(path,readFileSync(path));
}

async function main() {
  const [stage,output,planPin,anchorPath,anchorPin,extra] = process.argv.slice(2);
  assert.ok(Boolean(anchorPath) === Boolean(anchorPin) && (!anchorPin || digest.test(anchorPin)),"Resume requires an exact frozen receipt path and digest");
  assert.ok(!extra && /^[a-z0-9-]{1,14}$/u.test(stage??"") && /^[a-z0-9-]{1,14}$/u.test(output??"") && digest.test(planPin??""),"Usage: bim-frozen-lock.ts SOURCE_STAGE LOCK_STAGE PLAN_SHA256 [FROZEN_RECEIPT RECEIPT_SHA256]");
  const original = resolve(process.cwd());
  const environment = { ...process.env, SEMIO_LANGUAGE: "en" };
  const stages = join(generated,stage!);
  const names = readdirSync(stages).sort();
  assert.ok(names.every(name=>/^[0-9]{2}$/u.test(name)),"Unexpected stage directory");
  const inputs = names.map(name=>join(stages,name));
  const plan = loadPlan(planPin!);
  let resume;
  if (anchorPath) {
    const bytes=readFileSync(anchorPath);
    assert.equal(sha(bytes),anchorPin,"Frozen anchor receipt changed");
    resume=JSON.parse(bytes.toString("utf8"));
    assert.ok(resume?.schema==="semio.bim.frozen-lock-input/v1" && resume.stage===stage && resume.planPin===planPin && digest.test(resume.sourceCut??"") && digest.test(resume.closure??""),"Frozen anchor does not match the reviewed plan");
  }
  const closure = resume?.closure ?? verifyFrozenLockInputsV1(original,inputs,plan);
  const controller = new AbortController();
  const cancel = () => controller.abort(new Error("Frozen lock resolution cancelled"));
  process.once("SIGINT",cancel);
  process.once("SIGTERM",cancel);
  const notice = (line: string) => console.log(line);
  try {
    const lock=async (snapshot:{root:string;digest:string})=>{
      if(resume)assert.equal(snapshot.digest,resume.sourceCut,"Frozen source generation changed");
      assert.equal(verifyFrozenLockInputsV1(snapshot.root,inputs,loadPlan(planPin!)),closure);
      const frozen = {schema:"semio.bim.frozen-lock-input/v1", snapshot:snapshot.root, sourceCut:snapshot.digest, planPin, closure, stage, output };
      const receiptPath = join(generated, output + "-source.json");
      const receipt = JSON.stringify(frozen, null, 2) + "\n";
      if (resume && existsSync(receiptPath)) assert.equal(readFileSync(receiptPath, "utf8"), receipt, "Existing frozen receipt differs");
      else writeFileSync(receiptPath, receipt, { flag: "wx" });
      const checkpoint = environment.BIM_FROZEN_LOCK_CHECKPOINT;
      const selection = checkpoint?.match(/^([a-z0-9-]{1,14}):([a-f0-9]{64})$/u);
      assert.ok(!checkpoint || selection && resume && anchorPin, "Checkpoint requires a pinned frozen receipt and lock selection");
      const retained = selection && anchorPin ? readLockCheckpoint(join(generated, selection[1]!), selection[2]!, anchorPin, snapshot.digest) : undefined;
      console.log(JSON.stringify({status:"frozen",...frozen}));
      const result = await stageLockBatchV1({
        root:snapshot.root, directory:join(generated,output!), inputs, files:[], language:"en", environment,
        online:true, notice, signal:controller.signal, resync:true,
      },{
        journal:null,
        cargo:request=>{
          request.signal?.throwIfAborted();
          const manifestAt = request.arguments.indexOf("--manifest-path");
          const manifest = request.arguments[manifestAt + 1];
          assert.ok(manifestAt >= 0 && manifest, "Governed Workspace lock manifest unavailable");
          const previous = retained?.(manifest);
          if (previous) {
            const lockFile = join(request.overlay, dirname(manifest), "Cargo.lock");
            if (!existsSync(lockFile) || !previous.equals(landLiveBytesV1(lockFile))) landReplaceOverlayFileV1(lockFile, previous);
            notice("[stage] retained governed lock " + dirname(manifest));
            return Promise.resolve({ status: 0, output: "Retained governed result from the frozen checkpoint" });
          }
          prepareFrozenWorkspaceLockV1(request.overlay,request.arguments);
          return stageCargoIngressV1({...request,root:original});
        },
      });
      console.log(JSON.stringify(result));
      assert.equal(result.status,"passed","Frozen native lock resolution failed");
      assert.equal(verifyFrozenLockInputsV1(snapshot.root,inputs,loadPlan(planPin!)),closure);
    };
    if(resume) await withExistingCheckoutSnapshotV1(original,resume.snapshot,controller.signal,lock);
    else await withCheckoutSnapshotV1({
      workspace:original, environment, signal:controller.signal, omitGeneratedOutputs:true, settle:false,
      onProgress:event=>notice(event.text), onEvent:notice,
    },lock);
  } finally {
    process.off("SIGINT",cancel);
    process.off("SIGTERM",cancel);
  }
}

if(import.meta.main) await main();
