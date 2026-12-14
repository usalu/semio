import { test, expect } from "bun:test";
import { undispatchedWorkerRoles } from "./authorizer-parser-draft.mjs";

const entry = "root/entry.ts", worker = "root/worker.mjs", role = 'export const WALK_ROLE_V1="--semio-role=walk";';
const valid = `import {WALK_ROLE_V1,runWalk} from "./worker.mjs";
function capturedAuxiliaryRoleV1(args){return args.length!==1?undefined:args[0]===WALK_ROLE_V1?"walk":undefined}
function runCapturedRepositoryKernelV1(args){const role=capturedAuxiliaryRoleV1(args);return runCapturedCommandKernelV1(args,role==="walk"?()=>runWalk():undefined)}`;
const check = source => undispatchedWorkerRoles(new Map([[entry, source], [worker, role]]), entry);
test("full role to label to handler chain", () => expect(check(valid)).toEqual([]));
test("comments cannot spoof comparison", () => expect(check(valid.replace('args[0]===WALK_ROLE_V1', 'false') + '\n// args[0]===WALK_ROLE_V1?"walk":undefined')).toEqual(["--semio-role=walk"]));
test("strings cannot spoof handler", () => expect(check(valid.replace('role==="walk"?()=>runWalk():undefined', 'undefined') + '\nconst fake=\'role==="walk"?runWalk:undefined\';')).toEqual(["--semio-role=walk"]));
test("wrong label or handler is refused", () => { expect(check(valid.replace('role==="walk"', 'role==="other"'))).toEqual(["--semio-role=walk"]); expect(check(valid.replace('()=>runWalk()', 'undefined'))).toEqual(["--semio-role=walk"]); });
test("wrong worker source is refused", () => expect(check(valid.replace('./worker.mjs', './other.mjs'))).toEqual(["--semio-role=walk"]));
test("missing entry is ignored", () => expect(undispatchedWorkerRoles(new Map([[worker, role]]), entry)).toEqual([]));
