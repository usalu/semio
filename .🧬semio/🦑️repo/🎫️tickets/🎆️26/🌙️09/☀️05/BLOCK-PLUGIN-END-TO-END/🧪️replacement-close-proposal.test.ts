import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import { DocumentAttachmentLaneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";

const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/";
const patch = readFileSync(new URL("./🗑️generated/📄️replacement-close.patch", import.meta.url), "utf8");
function patched(path: string): string {
  const marker = `--- a/${path}\n+++ b/${path}\n`, section = patch.split(marker)[1]?.split("--- a/")[0];
  if (!section) throw Error("missing patch");
  const original = readFileSync(path, "utf8").split("\n"), out: string[] = []; let at = 0;
  for (const chunk of section.split(/(?=^@@ )/mu)) {
    if (!chunk.startsWith("@@ ")) continue;
    const lines = chunk.split("\n"), header = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(lines.shift()!);
    if (!header) throw Error("invalid patch");
    const start = Number(header[1]) - 1; out.push(...original.slice(at, start)); at = start;
    for (const line of lines) { if (!line) continue; const kind = line[0], body = line.slice(1); if (kind === " " || kind === "-") { if (original[at++] !== body) throw Error("patch context changed"); } if (kind === " " || kind === "+") out.push(body); }
  }
  out.push(...original.slice(at)); return out.join("\n");
}
function node(source: string, match: (node: ts.Node) => boolean): ts.Node {
  const tree = ts.createSourceFile("candidate.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX); let found: ts.Node | undefined;
  const visit = (item: ts.Node): void => { if (!found && match(item)) found = item; if (!found) ts.forEachChild(item, visit); }; visit(tree);
  if (!found) throw Error("candidate boundary missing"); return found;
}
function evaluate(expression: string, env: object): any {
  const javascript = ts.transpileModule(`const value = ${expression};`, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  return new Function("env", `with (env) { ${javascript}; return value; }`)(env);
}

test("actual close and beforeReplace observe the raw lane failure and wait for writer release", async () => {
  const closeSource = patched(base + "🗄️shell-uri-documents/🟠️close-document/🟦️.ts");
  const closeDecl = node(closeSource, x => ts.isVariableDeclaration(x) && x.name.getText() === "closeDocument" && !!x.initializer) as ts.VariableDeclaration;
  const closeCall = closeDecl.initializer as ts.CallExpression;
  const beforeSource = patched(base + "📤️document-transfer-tabs/🔶️scope/🟦️.tsx");
  const before = node(beforeSource, x => ts.isPropertyAssignment(x) && x.name.getText() === "beforeReplace") as ts.PropertyAssignment;
  let release!: () => void; const releaseWait = new Promise<void>(done => { release = done; }); const events: string[] = [];
  const plugin = {}, session = { instanceId: 7, pluginId: "p", app: { id: "app" } };
  const identity = patched(base + "🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts");
  const constructor = node(identity, x => ts.isNewExpression(x) && x.expression.getText() === "DocumentAttachmentLaneV1") as ts.NewExpression;
  const port = { retire: async () => { events.push("detach"); throw Error("physical close failed"); } };
  const documentPortsRef = { current: new Map([[plugin, new Map([[7, port]])]]) };
  const detach = evaluate(constructor.arguments![0]!.getText(), { documentPortsRef, plugin, instanceId: 7, logUnlessRetiredV1: () => () => {} });
  const lane = new DocumentAttachmentLaneV1(detach);
  await lane.attach("old-client", () => true, async () => {});
  const entry: any = { clientInstanceId: "old-client", plugin, session, documentId: "doc", openingReference: {}, persistenceBindings: [{ kind: "browser", key: "doc", epoch: 1 }], replacements: { invalidate() {} }, rejectReady() {}, port: null, status: { pendingMutations: 0 } };
  const map = new Map([["doc", entry]]), ref = (current: any) => ({ current });
  const no = () => {}, state = () => {};
  const core: any = { tutorialRunRef: ref(null), loadedPluginsRef: ref([{ handle: plugin }]), openDocumentSessionsRef: ref(map), closeDocumentRef: ref(null) };
  const env: any = { SPACE_INDEX_DOCUMENT_ID: "index", window: {}, openDocumentSessionsRef: ref(map), cancelSpaceArtifactCreationsForRuntime: no, backboneWorkerRef: ref(null), backgroundSpaceIndexSessionsRef: ref(null), setSpaceArtifactCreationCatalog: state, setSpaceArtifactCreationCatalogUi: state, socketActorReadyRef: ref(new Map()), inferencePortOpeningRef: ref(null), inferencePortOwnerRef: ref(null), retainInferencePortOwnerAfterCloseV1: () => null, dispatch: no, retireDocumentAttachment: () => lane.close("old-client"), localDocumentOwnerRegistry: { retire: no }, liveDialogRef: ref(null), closeOwnedDialog: no, core, tutorialDrivenRef: ref({}), retireBrowserActorUi: no, rebootstrapDiscardedSessionsRef: ref(new Set()), setInferenceHistoryByRuntimeKey: state, setPresencePeersByRuntimeKey: state, setBootstrapUiByDocument: state, setExecutionTargetUiByDocument: state, directoryScopedOwnersRef: ref(new Map()), spaceDirectoryHistoriesRef: ref(new Map()), discardedDocumentsRef: ref(new Set()), encodeBackboneWorkerRequest: (x: unknown) => x, releaseBrowserDocumentBindingV1: async () => { events.push("release waiting"); await releaseWait; events.push("released"); }, console, activeBrowserAttachment: () => ({ session, runtimeKey: "doc", entry }), browserWriteGoneV1: () => true, browserDocumentWritersV1: { open: () => { events.push("restore"); } } };
  core.closeDocumentRef.current = evaluate(closeCall.arguments[0]!.getText(), env);
  const beforeReplace = evaluate(before.initializer.getText(), env);
  let settled = false; const pending = beforeReplace(new AbortController().signal).finally(() => { settled = true; });
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(events).toContain("detach"); expect(settled).toBe(false); expect(map.has("doc")).toBe(false);
  release(); const failure = await pending.catch((error: unknown) => error);
  expect(failure).toBeInstanceOf(AggregateError); expect(failure.message).toBe("document-close.retirement-failed"); expect(failure.errors[0].message).toBe("physical close failed");
  expect(events).toEqual(["release waiting", "detach", "released"]); expect(events).not.toContain("restore");
});


test("all candidate owner files remain syntactically valid", () => {
  for (const name of ["🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts", "🗄️shell-uri-documents/🟠️close-document/🟦️.ts", "📤️document-transfer-tabs/🔶️scope/🟦️.tsx"]) {
    const result = ts.transpileModule(patched(base + name), { fileName: name, compilerOptions: { target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.ReactJSX }, reportDiagnostics: true });
    expect(result.diagnostics ?? []).toEqual([]);
  }
});
