import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import laws from "./portable-bound-retirement.json";
import { openPickedFileV1, type PickedFileFlowPortV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import { boundPickedFileFlowV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📥️open-and-bind/🟦️.ts";

test.each(laws)("$case retires exactly the cold import instance", async ({phase, expected}) => {
  const oracle = new Database(":memory:");
  try {
    oracle.run("CREATE TABLE custody(seq INTEGER PRIMARY KEY, step TEXT)");
    const stage = (step: string) => { oracle.run("INSERT INTO custody(step) VALUES (?)", [step]); };
    const control = new AbortController();
    const flow: PickedFileFlowPortV1<string, File> = {
      select: async () => new File(["LOCATION,example\n"], "station.epw"),
      claim: () => true,
      release: () => { stage("release"); },
      track: () => ({signal: control.signal, cancel: () => control.abort(), finish: () => { stage("finish"); }, progress: () => {}}),
      route: async () => ({kind: "routed", artifactRef: "s.stdio.epw@energyplus/*", resolution: {} as never}),
      resolveOwner: async () => "EPW",
      importInto: async () => 42,
      destroy: async (owner, instanceId) => {
        expect([owner, instanceId]).toEqual(["EPW", 42]);
        stage("destroy");
        if (phase === "destroy") control.abort(new Error("cancel during retirement"));
      },
      commit: () => { throw Error("unbound publication"); },
      report: () => { stage("reported"); },
      notify: (outcome) => { stage(outcome.kind); },
    };
    await openPickedFileV1(boundPickedFileFlowV1(flow, {action:"bind", captureAction:"capture", extensions:[".epw"]}, {
      invokingAlive: () => true,
      keep: async () => { stage("keep"); return {artifactId:"source", snapshot:{hash:"a".repeat(64), size:1}, retireImportedInstance:true}; },
      show: async () => { stage("show"); return true; },
      returnToInvoker: () => { stage("focus"); },
      dispatch: () => { throw Error("unbound dispatch"); },
      capture: async () => {
        stage("capture");
        if (phase === "capture") control.abort(new Error("cancel during capture"));
      },
      tell: () => { stage("notice"); },
      report: () => { stage("bind-reported"); },
      locale: () => "en",
    }));
    expect(oracle.query<{step:string}, []>("SELECT step FROM custody ORDER BY seq").all().map(row => row.step)).toEqual(expected);
  } finally { oracle.close(); }
});
