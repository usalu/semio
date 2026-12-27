type CutIdentity = Readonly<{sourceRoot:string;sourceDigest:string;workspaceRoot:string;engineFacet:string;sourceCutComponent?:string}>;

/** 🪪️ Rechecks the same issued cut across one held session read. */
export async function checkedCutSessionV1<T>(readCut: () => Promise<CutIdentity>, readSession: (cut: CutIdentity) => Promise<T>, expected: Readonly<{sourceRoot:string;sourceDigest:string}>, check: () => void): Promise<Readonly<{value:T;sourceCutDigest:string}>> {
  check();
  const before = await readCut();
  check();
  if (before.sourceRoot !== expected.sourceRoot || before.sourceDigest !== expected.sourceDigest) throw Error("retained source cut differs from server scope");
  const value = await readSession(before);
  check();
  const after = await readCut();
  check();
  if (before.sourceDigest !== after.sourceDigest || before.workspaceRoot !== after.workspaceRoot || before.sourceRoot !== after.sourceRoot || before.engineFacet !== after.engineFacet || before.sourceCutComponent !== after.sourceCutComponent) throw Error("retained source cut changed during session read");
  return Object.freeze({ value, sourceCutDigest: before.sourceDigest });
}
