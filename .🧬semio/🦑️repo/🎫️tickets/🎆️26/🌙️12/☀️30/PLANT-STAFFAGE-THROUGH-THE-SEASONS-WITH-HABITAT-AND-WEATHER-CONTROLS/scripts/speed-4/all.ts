/* before and after of the four heaviest plants, one child process after the other under this process's capacity grant, each started only while memory is calm; all.ts <base module tree> <svg folder> [before|after|both] */
import { execFileSync } from "node:child_process";
import { join } from "node:path";
const [base, out, which = "both"] = process.argv.slice(2) as [string, string, string?];
const PLANTS = [["weeping-willow", "full-leaf"], ["sycamore-maple", "full-leaf"], ["fig-tree", "full-leaf"], ["european-larch", "full-needle"]] as const;
for (const [id, stage] of PLANTS) for (const side of which === "both" ? ["before", "after"] : [which]) {
  while (execFileSync("sysctl", ["-n", "kern.memorystatus_vm_pressure_level"]).toString().trim() !== "1") Bun.sleepSync(5000);
  const child = Bun.spawnSync([process.execPath, join(import.meta.dir, "one.ts"), id, stage, join(out, `${side}-${id}.svg`)], { env: { ...process.env, BASE: side === "before" ? base : "" }, stdout: "pipe", stderr: "pipe" });
  console.log(side, child.exitCode === 0 ? child.stdout.toString().trim().slice(0, 500) : `${id} exit ${child.exitCode} ${child.stderr.toString().slice(-500)}`);
}
