import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),parent=await readFile(join(gen,"bim-recovery-adoption-custody-stage/review.json"));if(sha(parent)!=="636dd3021237dfcf89fb00c9f2c1cbf05b55802c7768deb4cc431b249162acbc")throw Error("parent changed");const base=JSON.parse(await readFile(join(gen,"bim-candidate-source-1625.json"),"utf8"));const path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts",before=await readFile(join(base.root,path),"utf8");if(sha(before)!=="292a82d1b4d165e7c9cea625f86adfe5f530134ed3756930eec428f8b9ff2b9a")throw Error("source changed");const once=(text:string,needle:string,repl:string)=>{const i=text.indexOf(needle);if(i<0||i!==text.lastIndexOf(needle))throw Error("anchor changed: "+needle);return text.slice(0,i)+repl+text.slice(i+needle.length)};
let source=once(before,'import { localizedTextsV1 } from "../📣️replay-refusal/🟦️.ts";','import { localizedTextsV1 } from "../📣️replay-refusal/🟦️.ts";\nimport { RecoveryAdoptionCustodyV1, type RecoveryCreatedInstanceV1, type RecoveryPortAdoptionResultV1 } from "./adoption-custody.ts";');source=once(source,'readonly adopt: (previous: number, instanceId: number, reopens: boolean) => void;','readonly adopt: (previous: number, created: RecoveryCreatedInstanceV1, reopens: boolean) => RecoveryPortAdoptionResultV1;');source=once(source,'phase: "restarting" | "restarted" | "stopped";','phase: "restarting" | "restarted" | "stopped" | "retiring" | "retired" | "deferred" | "cleanup-failed";');source=once(source,'attempt: number; recovering: boolean };','attempt: number; recovering: boolean; cleanup?: { custody: RecoveryAdoptionCustodyV1<D>; reportedFailure: boolean }; unconfirmed?: RecoveryCreatedInstanceV1; retired?: boolean };');source=once(source,'    this.subjects.set(key, subject);\n    const recovering = subject.recovering;','    if (subject.cleanup || subject.unconfirmed) return Promise.reject(new Error("recovery-cleanup-pending"));\n    if (subject.retired) return Promise.reject(new Error("recovery-retired-custody-held"));\n    this.subjects.set(key, subject);\n    const recovering = subject.recovering;');source=once(source,'    if (!subject) return Promise.resolve();\n    subject.crashes = [];','    if (!subject || subject.retired || subject.unconfirmed) return Promise.resolve();\n    if (subject.cleanup) return this.continueRetirement(key);\n    subject.crashes = [];');source=once(source,'  /** 🗂️ The documents of a program that waits for another try. */',`  /** 🧹 Advances exactly one retained retirement poll without releasing unsaved documents early. */
  async continueRetirement(key: string): Promise<void> {
    const subject = this.subjects.get(key), cleanup = subject?.cleanup;
    if (!subject || !cleanup) return;
    const status = await cleanup.custody.poll();
    if (subject.cleanup !== cleanup) return;
    if (status.kind === "retiring") return;
    if (status.kind === "cleanup-failed") {
      if (!cleanup.reportedFailure) { cleanup.reportedFailure = true; this.announce(key, subject, "cleanup-failed"); }
      return;
    }
    if (status.kind === "released") throw new Error("recovery-custody-already-released");
    const documents = cleanup.custody.takeDocuments();
    if (documents !== subject.documents) throw new Error("recovery-document-custody-changed");
    subject.cleanup = undefined;
    subject.recovering = false;
    subject.retired = status.kind === "stale";
    this.announce(key, subject, status.kind === "stale" ? "retired" : "deferred");
  }

  /** 🗂️ The documents of a program that waits for another try. */`);source=once(source,'      port.adopt(previous, instanceId, documents.length > 0);\n      subject.instanceId = instanceId;',`      const created: RecoveryCreatedInstanceV1 = Object.freeze({ handle: port, instanceId });
      let adoption: RecoveryPortAdoptionResultV1;
      let custody: RecoveryAdoptionCustodyV1<D> | undefined;
      try {
        adoption = port.adopt(previous, created, documents.length > 0);
        if (adoption.kind !== "adopted") custody = new RecoveryAdoptionCustodyV1(created, documents, adoption);
      } catch {
        subject.unconfirmed = created;
        this.announce(key, subject, "cleanup-failed");
        return;
      }
      if (custody) {
        subject.cleanup = { custody, reportedFailure: false };
        this.announce(key, subject, "retiring");
        await this.continueRetirement(key);
        return;
      }
      subject.instanceId = instanceId;`);new Bun.Transpiler({loader:"ts"}).transformSync(source);const out=join(gen,"bim-recovery-owner-custody-stage");await mkdir(out,{recursive:true});const after=sha(source);await writeFile(join(out,after),source);const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(parent),changes:[{path,before:sha(before),after,source:"object",stage:"host"}]});await writeFile(join(out,"review.json"),manifest);console.log(sha(manifest));
