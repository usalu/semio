import { lstat, open } from "node:fs/promises";

export async function keeperJsonV1(path: string): Promise<any | undefined> {
  try {
    const info = await lstat(path);
    if (!info.isFile() || info.isSymbolicLink() || info.size > 1_048_576) return;
    const file = await open(path, "r");
    try {
      const buffer = Buffer.alloc(1_048_577), { bytesRead } = await file.read(buffer, 0, buffer.length, 0);
      if (bytesRead > 1_048_576) return;
      try { return JSON.parse(buffer.subarray(0, bytesRead).toString("utf8")); } catch { return; }
    } finally { await file.close(); }
  } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return; throw error; }
}

export function keeperCandidateV1(ready: any, pid: number, born: string, ancestry: (pid: number) => readonly {pid:number;started:string}[]): boolean {
  return !!ready?.lease && Number.isSafeInteger(ready.lease.pid) && ancestry(ready.lease.pid).some(row => row.pid === pid && row.started === born);
}
