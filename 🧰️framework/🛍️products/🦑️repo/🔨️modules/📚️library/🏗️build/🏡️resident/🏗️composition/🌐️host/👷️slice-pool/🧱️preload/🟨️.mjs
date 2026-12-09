/** 🧱️ Loads, before a slice read starts, every module the host capacity layer imports lazily while it runs (the gate, its status, the hand-over, the upgrade, the warden loop and what they name). A module loaded now is served from the module registry for the rest of the read, so a peer that moves or half-writes one of these files meanwhile cannot end the read with "Cannot find module" and a restart: the read completes against the implementation it started with.
 * @see ./🧪️tests/🟦️.ts */
export async function preloadSliceWorkerModulesV1(){
 await Promise.all([
  import("../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🤝️handover/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🔼️upgrade/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts"),
  import("../../../../../🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts"),
  import("../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts"),
 ]);
}
