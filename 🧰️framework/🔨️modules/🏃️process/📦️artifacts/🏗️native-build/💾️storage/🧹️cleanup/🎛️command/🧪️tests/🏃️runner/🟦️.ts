import { expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { receiveOrOpenScriptProcessInvocationV1 } from "../../../../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🏗️build/🎟️capacity/🟦️.ts";
import { createNativeImageBackingProbeV1 } from "../../../../🍎️image/🔁️detach/🟦️.ts";
import { nativeImageOwnedProbeRunnerV1 } from "../../🔭️probe.ts";
import cases from "./🔣️.json" with { type: "json" };

const expected = { acceptedStatuses: [0, 1], holderCensus: true } as const;

test("the owned image runner requires complete separated evidence for unheld and held backings", async () => {
  await receiveOrOpenScriptProcessInvocationV1(process.env, "native-image-runner-test", async invocation => {
    const control = scriptCompilerAdmissionControlV1(invocation, "image-holder-census", 10000);
    const run = nativeImageOwnedProbeRunnerV1(process.cwd(), control, { maximumBytes: 65536, maximumLines: 4096 });
    for (const row of cases) {
      if (row.signal !== null && process.platform === "win32") continue;
      const script = row.signal === null
        ? `process.stdout.write(${JSON.stringify(row.stdout)}); process.stderr.write(${JSON.stringify(row.stderr)}); process.exitCode = ${row.status};`
        : `process.kill(process.pid, ${JSON.stringify(row.signal)});`;
      const result = run(process.execPath, ["-e", script], undefined, expected);
      if (row.accepted) expect(await result, row.id).toBe(row.stdout);
      else await expect(result, row.id).rejects.toThrow();
    }

    if (process.platform !== "darwin") return;
    const probeControl = scriptCompilerAdmissionControlV1(invocation, "image-holder-probe", 10000);
    const directory = mkdtempSync(join(tmpdir(), "semio-backing-"));
    const image = join(directory, "fixed.dmg");
    try {
      writeFileSync(image, "x");
      const probe = createNativeImageBackingProbeV1({
        image,
        run: nativeImageOwnedProbeRunnerV1(directory, probeControl, { maximumBytes: 4194304, maximumLines: 65536 }),
      });
      const oracle = () => spawnSync("python3", ["-I", "-c", "import subprocess,sys\nr=subprocess.run(['lsof','-F','p','--',sys.argv[1]],capture_output=True,text=True)\nprint(1 if r.stdout.strip() else 0)", image], { encoding: "utf8" }).stdout.trim() === "1";
      expect(oracle()).toBe(false);
      expect(await probe.held()).toBe(false);
      const holder = Bun.spawn(["python3", "-I", "-c", "import sys,time\nf=open(sys.argv[1])\nprint('ready',flush=True)\ntime.sleep(30)", image], { stdout: "pipe" });
      try {
        await holder.stdout.getReader().read();
        expect(oracle()).toBe(true);
        expect(await probe.held()).toBe(true);
      } finally {
        holder.kill();
        await holder.exited;
      }
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  });
});
