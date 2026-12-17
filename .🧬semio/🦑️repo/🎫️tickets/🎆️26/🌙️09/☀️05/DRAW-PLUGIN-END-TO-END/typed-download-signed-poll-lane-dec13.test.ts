
test("typed download crossings preserve the full token and serialize read before retirement", async () => {
  const calls: string[] = [];
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const origin = { receiver: 0, operation: 91n, generation: 7n, sequence: 2, attempt: 3 };
  const child = { async invoke(path: string[], args: unknown[]) {
    expect(args).toEqual([origin]);
    calls.push(path[1]!);
    if (path[1] === "readTypedDownload") await gate;
    return { outcome: path[1] === "readTypedDownload" ? { tag: "pending" } : "accepted" };
  } };
  const session = { child, closed: false, pollTail: Promise.resolve() };
  const hub = { session } as unknown as ConstructorParameters<typeof ReservationPollLanes>[0];
  const lanes = new ReservationPollLanes(hub);
  const read = lanes.invokeTypedDownload(child as never, "readTypedDownload", origin as never, () => {});
  const retire = lanes.invokeTypedDownload(child as never, "retireTypedDownload", origin as never, () => {});
  await Promise.resolve();
  expect(calls).toEqual(["readTypedDownload"]);
  release();
  expect(await read).toEqual({ outcome: { tag: "pending" } });
  expect(await retire).toEqual({ outcome: "accepted" });
  expect(calls).toEqual(["readTypedDownload", "retireTypedDownload"]);
});
