import { it } from "vitest";
import { writeFileSync } from "node:fs";
import { SYSTEMS, playerView, systemById, type Phase } from "../../🔨️modules/🔄️rotation/🟦️.ts";
it("dump", () => {
  const out: string[] = [];
  const phases: Phase[] = ["serve", "receive", "transition", "attack", "defense" as Phase];
  for (const sys of ["5-1", "beach-2"] as const) {
    const system = systemById(sys);
    out.push(`## ${sys} roles=${system.roles.map((r) => r.id + ":" + r.name.en + "/" + r.name.de).join(", ")}`);
    out.push("rotations " + system.rotations.map((r) => `${r.id}:${r.name}`).join(", "));
    for (const r of system.roles) out.push(`ROLE ${r.id} job.en=${r.job?.en} | job.de=${r.job?.de}`);
    for (const rot of system.rotations) {
      for (const role of system.roles) for (const phase of phases) {
        try {
          const v = playerView(system, role.id as never, { rotation: rot.id as never, phase, serving: phase === "serve" });
          out.push(`R${rot.id} ${role.id} ${phase} zone=${v.zone} on=${v.onCourt} EN: ${v.explanation.en} | DE: ${v.explanation.de}`);
        } catch (e) { out.push(`R${rot.id} ${role.id} ${phase} ERR ${(e as Error).message}`); }
      }
    }
  }
  writeFileSync("/private/tmp/claude-501/texts.txt", out.join("\n"));
});
