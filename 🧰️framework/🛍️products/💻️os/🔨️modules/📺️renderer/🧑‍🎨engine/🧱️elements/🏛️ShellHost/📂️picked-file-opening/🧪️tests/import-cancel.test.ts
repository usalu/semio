import { expect,test } from "vitest";
import { DatabaseSync } from "node:sqlite";
import { setTimeout as delay } from "node:timers/promises";
import Ajv from "ajv";
import cases from "./import-cancel.json" with { type: "json" };
import schema from "./import-cancel.schema.json" with { type: "json" };
import { openPickedFileV1, type PickedFileFlowPortV1 } from "../🟦️.ts";

test("the cancelled importer vectors match the schema", () => {
  expect(new Ajv().validate(schema,cases)).toBe(true);
});

for (const row of cases) test(row.id, async () => {
  const started = Promise.withResolvers<void>();
  const late = Promise.withResolvers<number>();
  const settled = Promise.withResolvers<void>();
  const controller = new AbortController();
  const events: string[] = [];
  const reports: string[] = [];
  const progress: number[] = [];
  const retired: number[] = [];
  const db = new DatabaseSync(":memory:");
  db.exec("create table instances(id integer primary key, state text); insert into instances values (1,'active')");
  let busy = false;
  let attempt = 0;
  let oldProgress: (()=>void) | undefined;

  const port: PickedFileFlowPortV1<string,{name:string}> = {
    select: async () => ({name: attempt === 0 ? "old.ifc" : "new.ifc"}),
    claim: () => { if (busy) return false; busy = true; return true; },
    release: () => { busy = false; events.push("release"); },
    track: () => {
      const owned = ++attempt === 1 ? controller : new AbortController();
      return {signal:owned.signal, cancel:()=>owned.abort(), finish:()=>events.push("finish"), progress:value=>{progress.push(value);}};
    },
    route: async () => ({kind:"routed",artifactRef:"bim",resolution:{} as never}),
    resolveOwner: async () => "bim",
    importInto: async (_owner,_file,task) => {
      if (attempt !== 1) return row.newInstance;
      oldProgress = () => task.progress(92,100);
      started.resolve();
      const id = await late.promise;
      db.prepare("insert into instances values (?1,'unpublished')").run(id);
      return id;
    },
    commit: async (_owner,id,_task,adopt) => {
      db.exec("update instances set state='replaced' where state='active'");
      db.prepare("insert into instances values (?1,'active')").run(id);
      adopt();
      return true;
    },
    destroy: async (_owner,id) => {
      retired.push(id);
      try {
        if (!row.destroySucceeds) throw Error("cannot retire");
        db.prepare("delete from instances where id=?1 and state='unpublished'").run(id);
      } finally { settled.resolve(); }
    },
    report: (message) => { if (message.includes("could not be closed")) reports.push(message); },
    notify: ({kind}) => { events.push(kind); },
  };

  const opening = openPickedFileV1(port);
  await started.promise;
  controller.abort();
  let resolved = false;
  try {
    resolved = await Promise.race([opening.then(()=>true),delay(100).then(()=>false)]);
    expect(resolved).toBe(true);
    expect(busy).toBe(false);
    expect(events).toEqual(["cancelled","finish","release"]);
    oldProgress?.();
    expect(progress).toEqual([]);
    await openPickedFileV1(port);
    expect(events).toEqual(["cancelled","finish","release","opened","finish","release"]);
    expect(db.prepare("select id from instances where state='active'").all()).toEqual([{id:row.newInstance}]);
  } finally {
    if (row.late === "success") late.resolve(row.oldInstance);
    else late.reject(Error("late refusal"));
    await opening;
    if (resolved) {
      if (row.late === "success") await settled.promise;
      await delay(0);
    }
    const seen = db.prepare("select id from instances where state='active'").all();
    db.close();
    if (resolved) expect(seen).toEqual([{id:row.newInstance}]);
  }
  expect(retired).toEqual(row.expectedRetired);
  expect(reports).toHaveLength(row.expectedReports);
  expect(events).toEqual(["cancelled","finish","release","opened","finish","release"]);
});
