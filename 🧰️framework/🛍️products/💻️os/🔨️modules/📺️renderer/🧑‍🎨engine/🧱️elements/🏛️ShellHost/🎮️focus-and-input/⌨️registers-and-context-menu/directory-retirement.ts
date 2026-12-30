/** 🧹️ Gives the captured worker to its directory owner before retiring the worker. */
export function retireDirectoryWithWorkerV1<TOwner, TWorker extends { terminate(): void }>(worker: TWorker | null, owner: TOwner | null, prior: Promise<void> | undefined, retire: (owner: TOwner, worker: TWorker | null) => Promise<void>): Promise<void> | undefined {
  const pending = owner === null ? prior : retire(owner, worker);
  worker?.terminate();
  return pending;
}
