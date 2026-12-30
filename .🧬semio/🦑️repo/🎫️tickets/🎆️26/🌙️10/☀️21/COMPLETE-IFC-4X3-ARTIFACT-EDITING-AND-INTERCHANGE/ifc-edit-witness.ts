/** 🧱 Validates serialized IFC edit checkpoints; it does not authenticate their source. */
export function ifcEditCheckpointsV1(value: any): boolean {
  const stages = ["initial", "after-a", "after-b", "after-a-undo", "after-b-undo", "after-b-redo", "reload"];
  if (!value || typeof value.spaceId !== "string" || !value.spaceId.trim() || typeof value.documentId !== "string" || !value.documentId.trim() || typeof value.globalId !== "string" || !/^[0-3][0-9A-Za-z_$]{21}$/.test(value.globalId) || !Array.isArray(value.rows) || value.rows.length !== stages.length) return false;
  const { baseline, authoredA, authoredB } = value;
  if (![baseline, authoredA, authoredB].every(x => typeof x === "string") || new Set([baseline, authoredA, authoredB]).size !== 3) return false;
  const expected = [baseline, authoredA, authoredB, authoredB, baseline, authoredB, authoredB];
  return value.rows.every((row: any, i: number) => row && row.stage === stages[i] && row.spaceId === value.spaceId && row.documentId === value.documentId && [row.a, row.b].every((r: any) => r && r.globalId === value.globalId && r.kind === "IFCWALL" && r.name === expected[i]));
}
