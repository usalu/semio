import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./ordered-browser-release.cases.json";
import { nativeReleaseReceiptStateV1, nativeRunIdV1, nativeRunCommandV1, registryProducerStateV1 } from "./ordered-browser-release";

test("ordered browser release waits for the exact terminal native receipt", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{result:string}, [string,number | null]>("SELECT CASE WHEN ?1 = 'running' AND ?2 IS NULL THEN 'waiting' WHEN (?1 = 'finished' AND ?2 = 0) OR (?1 = 'failed' AND ?2 != 0) THEN 'settled' ELSE 'invalid' END AS result");
  const receipt = {id:nativeRunIdV1, pid:45268, startedAtMs:1798543688126, command:nativeRunCommandV1, state:"running", exitCode:null};
  for (const row of cases) {
    const result = nativeReleaseReceiptStateV1({...receipt, state:row.state, exitCode:row.exitCode});
    expect(result).toBe(row.result);
    expect(result).toBe(oracle.get(row.state,row.exitCode)?.result);
  }
  expect(nativeReleaseReceiptStateV1({...receipt,id:"20261229T112808126Z-45268-forged"})).toBe("invalid");
  expect(nativeReleaseReceiptStateV1({...receipt,pid:1})).toBe("invalid");
  expect(nativeReleaseReceiptStateV1({...receipt,command:receipt.command+"x"})).toBe("invalid");
  expect(nativeReleaseReceiptStateV1({...receipt,startedAtMs:1})).toBe("invalid");
});

test("optional registry predecessor requires its exact command, ID, PID and coherent state", () => {
  const id = "20261229T120000000Z-12345-abcdef";
  const run = {id, pid:12345, command:"repo run @semio-tech/s-dev-composition:generate --language=en", state:"running"};
  expect(registryProducerStateV1(id, run)).toBe("waiting");
  expect(registryProducerStateV1(id, {...run,state:"finished",exitCode:0})).toBe("settled");
  expect(registryProducerStateV1(id, {...run,state:"finished",exitCode:1})).toBe("invalid");
  expect(registryProducerStateV1(id, {...run,command:run.command+" --other"})).toBe("invalid");
  expect(registryProducerStateV1(id, {...run,pid:1})).toBe("invalid");
});
