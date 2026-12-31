/** 🔒️ Seals a snapshot's prerequisite under its issued attempt before selecting it. */
export async function prepareSnapshotEmitterV1<Request,Selection>(ports: {
  attempt(): Promise<{request: Request; settle(status: number): Promise<number>}>;
  ensure(request: Request): Promise<unknown>;
  selected(): Selection;
}): Promise<Selection> {
  const attempt = await ports.attempt();
  await ports.ensure(attempt.request);
  if (await attempt.settle(0) !== 0) throw Error("Snapshot descriptor emitter was not sealed");
  return ports.selected();
}
