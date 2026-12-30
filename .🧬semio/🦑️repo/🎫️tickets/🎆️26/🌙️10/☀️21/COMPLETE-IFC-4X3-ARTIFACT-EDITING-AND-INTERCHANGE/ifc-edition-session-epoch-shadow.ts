import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { plugin } from "bun";
export const path = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts");
export const preimage = "39275f17dabee30b2692f1037bcd278871eac9b1aa3535412d272cfdd6162540";
const original = readFileSync(path, "utf8");
if (createHash("sha256").update(original).digest("hex") !== preimage) throw Error("edition session preimage changed");
const replace = (s:string, before:string, after:string) => { if (s.split(before).length !== 2) throw Error("edition session anchor"); return s.replace(before, after); };
let source = replace(original, "  #state: EditionEditState | undefined;", "  #state: EditionEditState | undefined;\n  #generation = 0;\n  #pending: { worker: Worker; fail: (failure: unknown) => void } | undefined;");
source = replace(source, `  close(): void {
    this.#worker?.terminate();
    this.#worker = undefined;
  }`, `  close(): void {
    const worker = this.#worker;
    this.#worker = undefined;
    this.#generation++;
    if (worker) worker.terminate();
    if (worker && this.#pending?.worker === worker) this.#pending.fail(new Error("IFC edition session closed"));
  }`);
source = replace(source, `    this.#worker = new Worker(url, { type: "module" });
    try {`, `    this.#worker = new Worker(url, { type: "module" });
    const worker = this.#worker, generation = this.#generation;
    try {`);
source = replace(source, `      if (response.kind !== "opened") throw new Error("Invalid IFC worker response");
      this.#state = response.state;`, `      if (worker !== this.#worker || generation !== this.#generation) throw new Error("IFC edition session superseded");
      if (response.kind !== "opened") throw new Error("Invalid IFC worker response");
      this.#state = response.state;`);
source = replace(source, `    } catch (failure) {
      this.close();
      throw failure;
    }
  }

  #request`, `    } catch (failure) {
      if (worker === this.#worker && generation === this.#generation) this.close();
      throw failure;
    }
  }

  #request`);
source = replace(source, `      const worker = this.#worker!;
      const dispose = () => {`, `      const worker = this.#worker;
      if (!worker) { reject(new Error("IFC edition session closed")); return; }
      if (this.#pending) { reject(new Error("IFC edition session busy")); return; }
      const generation = this.#generation;
      let settled = false;
      const dispose = () => {`);
source = replace(source, `        worker.onmessageerror = null;
      };
      const fail = (failure: unknown) => {
        dispose();
        this.close();
        reject(failure);
      };`, `        worker.onmessageerror = null;
        if (this.#pending?.worker === worker) this.#pending = undefined;
      };
      const fail = (failure: unknown) => {
        if (settled) return;
        settled = true;
        dispose();
        if (this.#worker === worker && this.#generation === generation) this.close();
        reject(failure);
      };
      this.#pending = { worker, fail };`);
source = replace(source, `      worker.onmessage = ({ data }: MessageEvent<EditionMessage>) => {
        if (data.kind === "progress") {`, `      worker.onmessage = ({ data }: MessageEvent<EditionMessage>) => {
        if (settled || this.#worker !== worker || this.#generation !== generation) return;
        if (data.kind === "progress") {`);
source = replace(source, `        dispose();
        if (data.kind === "error") reject`, `        settled = true;
        dispose();
        if (data.kind === "error") reject`);
export { source };
export const postimage = createHash("sha256").update(source).digest("hex");
export function register():void { plugin({name:"edition-session-epoch",setup(build){build.onLoad({filter:/edition\.ts$/},args => args.path === path ? {contents:source,loader:"ts"} : undefined);}}); }
