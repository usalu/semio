import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtemp, readFile, rm, writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {residentWorkerStatusPhaseV1, observeResidentWorkerStatusV1, type ResidentWorkerStatusEvidenceV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const facts = (fixture: typeof vectors.cases[number]): ResidentWorkerStatusEvidenceV1 => {
  const value = structuredClone({request:vectors.request,before:structuredClone(vectors.custody),after:vectors.custody,answer:vectors.answer}) as Record<string, unknown>;
  for (const [member, replacement] of fixture.patch as [string, unknown][]) {
    const names = member.split(".");
    const key = names.pop()!;
    const record = names.reduce((at, name) => at[name] as Record<string, unknown>, value);
    record[key] = replacement;
  }
  return value as unknown as ResidentWorkerStatusEvidenceV1;
};

test("a resident needs one verified grant, service peer and process tree across the socket observation", () => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`WITH observations AS (
      SELECT key, json_extract(value,'$.request') r, json_extract(value,'$.before') b,
                  json_extract(value,'$.after') a, json_extract(value,'$.answer') s
      FROM json_each(?)
    )
    SELECT CASE WHEN NOT (r ->> '$.accepted') THEN 'staged'
      WHEN b = a AND b ->> '$.generation' = r ->> '$.generation'
        AND b ->> '$.grant.operation' = 'interactive-service' AND b ->> '$.grant.state' = 'held'
        AND b ->> '$.grant.retained' AND b ->> '$.grant.megabytes' = r ->> '$.megabytes'
        AND b ->> '$.bun.parentPid' = b ->> '$.grant.owner.pid'
        AND s ->> '$.pid' = b ->> '$.bun.pid' AND s -> '$.peer' = b -> '$.bun'
        AND s ->> '$.generation' = r ->> '$.generation' AND s ->> '$.implementation' = r ->> '$.implementation'
        AND NOT (s ->> '$.draining')
        AND CASE WHEN r ->> '$.client' = 'required'
          THEN s ->> '$.clientState' = 'running' AND s ->> '$.clientPid' = b ->> '$.client.pid'
            AND b ->> '$.client.parentPid' = b ->> '$.bun.pid' AND b ->> '$.client.bootAtMs' = b ->> '$.bun.bootAtMs'
          ELSE s ->> '$.clientState' = r ->> '$.client' AND s ->> '$.clientPid' IS NULL AND b ->> '$.client' IS NULL END
      THEN 'ready' ELSE 'pending' END AS phase FROM observations ORDER BY key`);
    const evidence = vectors.cases.map(facts);
    const expected = vectors.cases.map(item => item.expected);
    expect((oracle.all(JSON.stringify(evidence)) as {phase:string}[]).map(row => row.phase)).toEqual(expected);
    expect(evidence.map(residentWorkerStatusPhaseV1)).toEqual(expected);
  } finally {db.close();}
});

test("isolated custody is reread around the answer and an expired or cancelled observation cannot become ready", async () => {
  const root = await mkdtemp(join(tmpdir(),"worker-verify-"));
  const file = join(root,"custody.json"), evidence = facts(vectors.cases[0]!);
  const controller = new AbortController();
  const readCustody = async () => JSON.parse(await readFile(file,"utf8")) as NonNullable<ResidentWorkerStatusEvidenceV1["before"]>;
  try {
    await writeFile(file,JSON.stringify(evidence.before));
    expect(await observeResidentWorkerStatusV1(evidence.request, {readCustody, readAnswer:async()=>evidence.answer}, 5000, controller.signal)).toBe("ready");
    expect(await observeResidentWorkerStatusV1(evidence.request, {readCustody, readAnswer:async()=>{
      await rm(file);
      return evidence.answer;
    }}, 5000, controller.signal)).toBe("pending");
    await writeFile(file,JSON.stringify(evidence.before));
    let late!: (answer:ResidentWorkerStatusEvidenceV1["answer"])=>void;
    const unresponsive = new Promise<ResidentWorkerStatusEvidenceV1["answer"]>(resolve=>{late=resolve;});
    let observations = 0, pendingSignal:AbortSignal|undefined;
    expect(await observeResidentWorkerStatusV1(evidence.request, {
      readCustody:async()=>{observations++;return evidence.before;},
      readAnswer:signal=>{pendingSignal=signal;return unresponsive;},
    }, 25, controller.signal)).toBe("pending");
    expect(pendingSignal?.aborted).toBe(true);
    late(evidence.answer);
    await unresponsive;
    expect(observations).toBe(1);
    const stop = Error("stop");
    await expect(observeResidentWorkerStatusV1(evidence.request, {readCustody, readAnswer:async()=>{
      controller.abort(stop);
      return evidence.answer;
    }}, 5000, controller.signal)).rejects.toBe(stop);
  } finally {await rm(root,{recursive:true,force:true});}
});
