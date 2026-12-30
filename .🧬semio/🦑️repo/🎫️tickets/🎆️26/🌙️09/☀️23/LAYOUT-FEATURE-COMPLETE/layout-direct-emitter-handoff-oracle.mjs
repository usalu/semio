import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import ts from "typescript";

const [driverPath, emitterPath] = process.argv.slice(2);
const source = path => ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
const driver = source(driverPath);
const emitter = source(emitterPath);
const descend = (node, visit) => { visit(node); node.forEachChild(child => descend(child, visit)); };
const functions = (tree, name) => tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
const calls = (body, name) => {
  const found = [];
  descend(body, node => {
    if (ts.isCallExpression(node) && node.expression.getText().split(".").at(-1) === name) found.push(node);
  });
  return found;
};
const direct = functions(driver, "describeComponentsV1");
const rooted = functions(driver, "runRepositoryComponentDriverRootedV1");
const fresh = functions(emitter, "ensureFreshDescriptorEmitterV1");
assert.ok(direct && rooted && fresh);
assert.equal(calls(direct, "withComponentEmitterHandoffsV1").length, 1, "The direct release route owns one handoff lifecycle");
const publish = calls(rooted, "ensureFreshDescriptorEmitterV1");
assert.equal(publish.length, 1);
assert.equal(publish[0].arguments[4]?.getText(), "carried?.request", "Fresh or built descriptor publishes its caller's immutable reply");
const describe = calls(rooted, "withCompilerStoreDescriptorEmitterV1").filter(call => call.arguments[4]?.getText().includes("body(emitter,writer)"));
assert.equal(describe.length, 1);
assert.match(describe[0].arguments[6]?.getText() ?? "", /options\.releaseEmitter\?\.selected\(\)/u);
assert.equal(calls(fresh, "publishDescriptorEmitterReleaseReplyV1").length, 1, "The fresh shared borrower seals before releasing its reader");
assert.equal(calls(fresh, "buildDescriptorEmitterV1")[0]?.arguments[4]?.getText(), "release");
console.log("Direct release uses one managed nonce for both fresh and built emitters");
