/** 🗺️ One worker topology observation (`🧬️topology.json`). */
export type WorkerTopologyV1 = Readonly<{
  version: 1; observedAtMs: number; observer: string | null; group: string | null; storeAvailable: boolean; partial: boolean;
  groups: readonly Readonly<{id: string; roles: Readonly<Record<string, string>>; ports: Readonly<Record<string, number>>; peerGroups: readonly string[]; storeProtocol: string | null}>[];
  workers: readonly Readonly<{id: string; platform: string | null; addresses: readonly string[]; interfaces: readonly Readonly<{name: string | null; address: string; family: 4 | 6; prefix: number | null; scope: string | null}>[];
    addressObservedAtMs: number | null; sshPort: number | null; reach: string | null; replicaAtMs: number | null; replicaSync: boolean | null; workerState: string | null; workerStage: string | null; workerAtMs: number | null}>[];
}>;
/** 🗺️ Projects declared group roles and observed local-store worker facts with their source timestamps. */
export function projectTopologyV1(input: Readonly<Record<string, any>>): WorkerTopologyV1;
/** 📡️ Reads the selected worker's existing replica store without probing peers or launching remote commands. */
export function readTopologyV1(worktree: string, observedAtMs?: number, options?: Readonly<{budgetMs?: number; readText?: (path: any, options: any) => Promise<unknown>}>): Promise<WorkerTopologyV1>;
