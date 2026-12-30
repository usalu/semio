import { readFileSync } from "node:fs";

class CompareFence {
  #views = new Map();
  #jobs = new Map();
  #key(pane, generation) { return JSON.stringify([pane, generation]); }
  begin(pane, generation, revision) {
    const prior = this.#views.get(pane);
    if (prior) this.#jobs.get(this.#key(pane, prior.generation)).eligible = false;
    const key = this.#key(pane, generation);
    if (this.#jobs.has(key)) throw Error("generation-reused");
    this.#views.set(pane, { generation, revision });
    this.#jobs.set(key, { eligible: true, ready: false, progress: 0, closed: false });
  }
  edit(pane, revision) { this.#views.get(pane).revision = revision; }
  cancel(pane, generation) { this.#jobs.get(this.#key(pane, generation)).eligible = false; }
  progress(pane, generation, value) {
    const job = this.#jobs.get(this.#key(pane, generation));
    if (job.eligible && this.#views.get(pane).generation === generation) {
      if (value < job.progress) throw Error("progress-regression");
      job.progress = value;
    }
  }
  complete(pane, generation, revision) {
    const view = this.#views.get(pane), job = this.#jobs.get(this.#key(pane, generation));
    job.ready = job.eligible && view.generation === generation && view.revision === revision;
  }
  apply(pane, generation, revision) {
    const view = this.#views.get(pane), job = this.#jobs.get(this.#key(pane, generation));
    if (!job.eligible || !job.ready || view.generation !== generation || view.revision !== revision) return false;
    job.eligible = false;
    return true;
  }
  close(pane, generation) {
    const job = this.#jobs.get(this.#key(pane, generation));
    if (job.closed) throw Error("closed-twice");
    job.closed = true;
  }
}

const cases = JSON.parse(readFileSync(new URL("./compare-fence-vectors.json", import.meta.url), "utf8")).cases;
for (const test of cases) {
  const fence = new CompareFence(), published = [], closed = [];
  for (const [kind, pane, ...args] of test.events) {
    if (kind === "start") fence.begin(pane, ...args);
    else if (kind === "edit") fence.edit(pane, ...args);
    else if (kind === "cancel") fence.cancel(pane, ...args);
    else if (kind === "progress") fence.progress(pane, ...args);
    else if (kind === "complete") fence.complete(pane, ...args);
    else if (kind === "deliver") { if (fence.apply(pane, ...args)) published.push(pane + ":" + args[0]); }
    else if (kind === "close") { fence.close(pane, ...args); closed.push(pane + ":" + args[0]); }
    else throw Error("invalid-event");
  }
  if (JSON.stringify(published) !== JSON.stringify(test.published) || JSON.stringify(closed) !== JSON.stringify(test.closed)) throw Error(test.name);
}
console.log(cases.length + " fence vectors passed");
