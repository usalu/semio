import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";
import { answersForCameraV1, canvasInteractionV1 } from "../../../🧾️meta/🟦️.ts";

test("only an authorized live canvas reports a requested or uncovered camera", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const path = new URL("../../🟦️.tsx", import.meta.url);
  const file = ts.createSourceFile(path.pathname, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const effects: ts.CallExpression[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.getText(file) === "useEffect" && (node.getText(file).includes("return onCameraAskedV1(") || node.getText(file).includes("return documentSwitchesV1.subscribe("))) effects.push(node);
    ts.forEachChild(node, visit);
  };
  visit(file);
  expect(effects.length).toBe(2);
  const source = ts.transpileModule(effects.map((effect) => `${effect.getText(file)};`).join("\n"), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;
  const db = new Database(":memory:");
  for (const row of fixture.cases) {
    let cameraAsked: (() => void) | undefined, switchChanged: (() => void) | undefined, covered = true;
    const calls: unknown[][] = [], cleanups: (() => void)[] = [];
    const camera = row.camera ? { x: 1, y: 2, zoom: 3 } : null;
    const setup = new Function("useEffect", "tellsCamera", "cameraSyncRef", "cameraRef", "layersJsonRef", "canvasInteractionV1", "dispatch", "onCameraAskedV1", "documentSwitchesV1", source);
    setup((effect: () => (() => void) | undefined) => { const cleanup = effect(); if (cleanup) cleanups.push(cleanup); }, answersForCameraV1(row.authorized, undefined), { current: row.live }, { current: camera }, { current: undefined }, canvasInteractionV1, (...args: unknown[]) => { calls.push(args); }, (listener: () => void) => { cameraAsked = listener; return () => { cameraAsked = undefined; }; }, { current: () => covered ? {} : null, subscribe: (listener: () => void) => { switchChanged = listener; return () => { switchChanged = undefined; }; } });
    cameraAsked?.();
    covered = false;
    switchChanged?.();
    const oracle = db.query<{ count: number }, [number, number, number]>("select 2 * (?1 and ?2 and ?3) count").get(Number(row.authorized), Number(row.live), Number(row.camera))!.count;
    expect(calls.length, row.id).toBe(row.dispatches);
    expect(calls.length, row.id).toBe(oracle);
    for (const call of calls) expect(call, row.id).toEqual(["setCamera", { camera }, "tick"]);
    for (const cleanup of cleanups) cleanup();
    expect(cameraAsked, row.id).toBeUndefined();
    expect(switchChanged, row.id).toBeUndefined();
  }
  db.close();
});
