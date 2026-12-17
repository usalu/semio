import { join } from "node:path";
const digestFile = Bun.file(join(import.meta.dir, "🗑️generated", "fem-authoring-87-verified-digest.txt"));
const stable = "916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465";
while (!(await digestFile.exists())) await Bun.sleep(10000);
const digest = (await digestFile.text()).trim();
if (!/^[0-9a-f]{64}$/.test(digest) || digest === stable) throw Error("The verified v87 digest is invalid or is the stable digest");
for (const [dimension, port] of [["2d", 6177], ["3d", 6178]] as const) {
  const child = Bun.spawn([process.execPath, join(import.meta.dir, "fem-gumball-window-smoke.ts"), dimension, `http://127.0.0.1:${port}/`], { env: { ...process.env, FEM_EXPECTED_DIGEST: digest }, stdout: "inherit", stderr: "inherit" });
  if (await child.exited !== 0) throw Error(`${dimension} candidate window smoke failed`);
}
