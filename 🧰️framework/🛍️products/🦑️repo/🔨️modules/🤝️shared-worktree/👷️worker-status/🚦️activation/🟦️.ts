import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const [staged, pending, ready] = schema.$defs.phase.enum as ["staged", "pending", "ready"];
export type WorkerStatusActivationPhaseV1 = typeof staged | typeof pending | typeof ready;
export type WorkerStatusActivationObservationV1 = Readonly<{
  generation: string;
  accepted: boolean;
  verifiedGrantGeneration: string | null;
  verifiedServiceGeneration: string | null;
}>;

/** ⏳️ Names the phase an installation may claim before any readiness evidence exists: never ready. */
export const workerStatusProvisioningPhaseV1 = (accepted: boolean): typeof staged | typeof pending => accepted ? pending : staged;

/** 🚦️ Reports provisioning progress from generation-bound observations supplied by the supervisor and physical admission owner. */
export function workerStatusActivationV1(observation: WorkerStatusActivationObservationV1): WorkerStatusActivationPhaseV1 {
  return observation.accepted && observation.verifiedGrantGeneration === observation.generation && observation.verifiedServiceGeneration === observation.generation ? ready : workerStatusProvisioningPhaseV1(observation.accepted);
}
