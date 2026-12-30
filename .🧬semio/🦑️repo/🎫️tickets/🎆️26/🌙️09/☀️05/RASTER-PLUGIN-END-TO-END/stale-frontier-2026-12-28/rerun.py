import sys,json,re
B=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/"
F=B+"🟦️.ts"
s=open(F).read()
def sub(a,b,n=1):
    global s
    assert s.count(a)==n,(a[:90],s.count(a)); s=s.replace(a,b)
sub('      if (actionError instanceof SemioFaultError && actionError.fault.code === STALE_FAULT_CODE && attempt < OVERTAKEN_RETRY_LIMIT_V1) continue;\n      const authenticated',
'''      if (actionError instanceof SemioFaultError && actionError.fault.code === STALE_FAULT_CODE) {
        if (attempt < OVERTAKEN_RETRY_LIMIT_V1) continue;
        if (inputActionNotifiesV1(inputOrigin, action.action)) core.showTransientNotice(localizedLabelTextV1(historyLabels.overtaken, core.uiLocaleRef.current), "warning", STALE_FAULT_CODE);
        return refuse("not-applied", STALE_FAULT_CODE, true);
      }
      const authenticated''')
sub('''    return refuse("not-applied", historyLabels.code, true);
  };
  try {
    for (let attempt = 0; ; attempt += 1) {''','''    return refuse("not-applied", historyLabels.code, true);
  };
  const overtaken = (): InputOutcomeV1 => {
    if (inputActionNotifiesV1(entry.provenance.origin, action.action)) core.showTransientNotice(localizedLabelTextV1(historyLabels.overtaken, uiLocale), "warning", STALE_FAULT_CODE);
    return refuse("not-applied", STALE_FAULT_CODE, true);
  };
  let held: (() => void) | undefined;
  try {
    const origin = entry.provenance.origin, person = origin !== "guest" && origin !== "replay" && origin !== "tick";
    const commits = action.action !== "canvasPointerMove" && action.action !== "setCamera" && lifecycle?.taskTitle === undefined && !/^(export|import)/.test(action.action);
    if (commits) held = await plugin.commitHold?.(targetSession.instanceId, person);
    else if (person) await plugin.commitTurn?.(targetSession.instanceId);
    else await plugin.commitSettled?.(targetSession.instanceId);
    for (let attempt = 0; ; attempt += 1) {''')
sub('      let release: (() => void) | undefined;\n      let atWork','      let atWork')
i=s.index('      const origin = entry.provenance.origin, person = origin', s.index('for (let attempt = 0; ; attempt += 1) {\n      const lane'))
j=s.index('      try {\n        response = await invokeProgramInputV1',i)
s=s[:i]+s[j:]
sub('        if (invokeError instanceof SemioFaultError && invokeError.fault.code === STALE_FAULT_CODE && attempt < OVERTAKEN_RETRY_LIMIT_V1) continue;\n        throw invokeError;',
'''        if (!(invokeError instanceof SemioFaultError) || invokeError.fault.code !== STALE_FAULT_CODE) throw invokeError;
        if (attempt < OVERTAKEN_RETRY_LIMIT_V1) continue;
        return overtaken();''')
sub('      atWork?.();\n      release?.();\n      if (action.action === "canvasPointerUp"','      atWork?.();\n      if (action.action === "canvasPointerUp"')
a='''        releaseSourceWork = holdSourceRevision(core, targetSession, plugin);
        continue;
      }
'''
sub(a,a+'''      held?.();
      if (completion?.fault?.fault.code === STALE_FAULT_CODE) return programInputResultV1(overtaken(), settledProgramOutputV1(response.output, startedOperation !== undefined, null));
''')
sub('        atWork?.();\n        release?.();\n        lane?.();','        atWork?.();\n        lane?.();')
# release after the catch
i=s.index('    let outcome: InputOutcomeV1;\n    const diagnostic')
k=s.index('\n  }',s.index('return outcome;\n',i))
end=k+len('\n  }')
s=s[:end]+' finally {\n    held?.();\n  }'+s[end:]
open(F,'w').write(s)
L=B+"🔣️.json"; d=json.loads(open(L).read())
d["overtaken"]={"en":"The document kept changing, so this action was not applied — do it again.","de":"Das Dokument hat sich laufend geändert, deshalb wurde diese Aktion nicht angewendet — bitte wiederholen."}
open(L,'w').write(json.dumps(d,ensure_ascii=False,indent=2)+"\n")
T=B+"🧪️tests/🟦️.ts"; t=open(T).read().rstrip("\n")
t=t.replace('import { dispatchProgramAction } from "../🟦️.ts";\n','''import { dispatchProgramAction } from "../🟦️.ts";
import { OVERTAKEN_RETRY_LIMIT_V1 } from "../../../../🏁️operation-settle/🟦️.ts";
import { createCommitOrderV1 } from "../../../../../🔌️PluginRuntime/🤫️commit-order/🟦️.ts";
''')
t+='''

/** 🏁️ A program whose first `overtaken[name]` turns for an input find the document written by someone else, sharing one commit order. */
function overtakenProgram(overtaken: Readonly<Record<string, number>>, locale: "en" | "de") {
  const attempts: Record<string, number> = {}, applied: string[] = [], notices: string[] = [];
  const order = createCommitOrderV1({ polls: () => 0, busy: () => false, changed: () => Promise.resolve(), turn: () => Promise.resolve() });
  const plugin = {
    commitHold: order.hold, commitTurn: order.turn, commitSettled: order.settled, committed: order.committed,
    handleAction: async (_instance: number, invocation: unknown) => {
      const name = Object.keys(overtaken).find((key) => new TextDecoder().decode(invocation as Uint8Array).includes(key)) ?? String(invocation);
      attempts[name] = (attempts[name] ?? 0) + 1;
      await new Promise((resolve) => setTimeout(resolve, 0));
      if (attempts[name]! <= overtaken[name]!) throw new SemioFaultError({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "superseded", scope: {}, retryable: false });
      applied.push(name);
      return { output: {}, requestedEffects: [] };
    },
  };
  const press = (name: string, inputSeq: number) => dispatchProgramAction({
    sessionWorkRef: { current: { begin: () => () => {} } },
    core: { localSourceOwnerRef: { current: null }, showTransientNotice: (text: string) => notices.push(text), activeWindowIdRef: { current: null }, uiLocaleRef: { current: locale } },
    historyStore: { get: () => ({}) },
    applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, refreshHistorySnapshot: async () => {}, observeLocalInteraction: () => {},
    awaitOperationSettle: async () => null, isCurrentEffectOwner: () => false,
    plugin,
    targetSession: { pluginId: "p", instanceId: 1, app: { id: "a", commands: [], modes: [], windowKinds: [] }, viewState: {} },
    action: { action: name },
    entry: { provenance: { origin: "user", inputSeq } },
    dispatchExtraInstances: [], dispatchViewState: {}, uiLocale: locale,
    applied: () => ({ kind: "applied" }),
    refuse: (reason: string) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  return { press, attempts, applied, notices };
}

test("an input overtaken by a write in every turn is given up after a bounded number of runs and says so in the person's language", async () => {
  for (const locale of ["en", "de"] as const) {
    const program = overtakenProgram({ paint: Number.POSITIVE_INFINITY }, locale);
    expect(await program.press("paint", 1)).toMatchObject({ kind: "refused" });
    expect(program.attempts).toEqual({ paint: OVERTAKEN_RETRY_LIMIT_V1 + 1 });
    expect(program.applied).toEqual([]);
    expect(program.notices).toEqual([labels.overtaken[locale]]);
  }
});

test("overtaken inputs are applied exactly once each and in the order they were given", async () => {
  const program = overtakenProgram({ first: OVERTAKEN_RETRY_LIMIT_V1, second: 0, third: 2 }, "en");
  await Promise.all([program.press("first", 1), program.press("second", 2), program.press("third", 3)]);
  expect(program.applied).toEqual(["first", "second", "third"]);
  expect(program.notices).toEqual([]);
});
'''
open(T,'w').write(t)
