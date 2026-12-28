/** 🧰️ A delayed release cannot replace the utility selected later in its window. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./orders.schema.json" with { type: "json" };
import { nextCanvasInputOrderV1, toolChoiceForShellV1 } from "../🟦️.ts";
import { noteAuthorUtilityIntentV1, noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../../🎯️requested-utility/🙋️author-choice/🟦️.ts";
import cases from "./orders.json" with { type: "json" };

test("physical input order takes precedence over delayed delivery", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const oracle = new Database(":memory:");
  oracle.exec("create table release(shell text, seq integer, mark integer); insert into release values ('one',1,1),('one',2,3); create table choice(shell text, window text, mark integer); insert into choice values ('one','left',2)");
  const overtaken = oracle.query("select exists(select 1 from choice c join release r on r.shell=c.shell where c.shell=?1 and c.window=?2 and r.seq=?3 and r.mark<c.mark) as value");
  const shells = new Map([["one", {}], ["two", {}]]);
  const shell = shells.get("one")!;
  const release = nextCanvasInputOrderV1();
  const choice = noteAuthorUtilityIntentV1(shell, "left");
  toolChoiceForShellV1(shell).delivers(1, release);
  toolChoiceForShellV1(shell).delivers(2, nextCanvasInputOrderV1());
  const check = () => {
    for (const row of cases) {
      expect(Boolean((overtaken.get(row.shell,row.window,row.answer) as {value:number}).value)).toBe(row.overtaken);
      expect(utilityAnswerIsOvertakenV1(shells.get(row.shell)!, row.window, row.answer)).toBe(row.overtaken);
    }
  };
  check();
  noteAuthorUtilityV1(shell, "left", 2, choice);
  check();
  oracle.close();
});
