import { Worker } from "node:worker_threads";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workerPath, reportDirectory, stem = "report", themeToStage] = process.argv.slice(2);
const { mkdir, writeFile } = await import("node:fs/promises");
if (themeToStage && !["light", "dark"].includes(themeToStage)) throw new Error("Unknown report theme");
const worker = pathToFileURL(resolve(workerPath));
const model = new URL("./🟦️.ts", worker);
const { printPanelManifestV1, printPanelRasterSizeV1 } = await import(model.href);
const panels = printPanelManifestV1(await Bun.file(resolve(reportDirectory, stem + ".panels")).text());
const pdf = new Uint8Array(await Bun.file(resolve(reportDirectory, stem + ".pdf")).arrayBuffer());
const pngSignature = "89504e470d0a1a0a";
const artifacts = [];

for (const theme of themeToStage ? [themeToStage] : ["light", "dark"]) {
  const directory = themeToStage ? resolve(reportDirectory, ".semio-panel-glass", stem) : reportDirectory;
  await mkdir(directory, { recursive: true });
  const panelWorker = new Worker(worker, {workerData: {version: 1, kind: "print-panel-glass", pdf, panels, theme}});
  let deadline;
  const images = await new Promise((accept, reject) => {
    deadline = setTimeout(() => reject(new Error("Panel worker timed out")), 90_000);
    panelWorker.once("message", (result) => {
      if (result.type === "complete") accept(result.images);
      else reject(result.error ?? new Error("Panel worker rejected the report"));
    });
    panelWorker.once("error", reject);
    panelWorker.once("exit", (code) => reject(new Error("Panel worker exited before results: " + code)));
  }).finally(async () => {
    clearTimeout(deadline);
    await panelWorker.terminate();
  });
  if (images.length !== panels.length) throw new Error("Panel cardinality differs");
  for (const [index, panel] of panels.entries()) {
    const {id, bytes} = images[index];
    const png = Buffer.from(bytes);
    const {width, height} = printPanelRasterSizeV1(panel.wPt, panel.hPt);
    if (id !== panel.id || png.subarray(0, 8).toString("hex") !== pngSignature || png.readUInt32BE(16) !== width || png.readUInt32BE(20) !== height)
      throw new Error("Panel output id, PNG format or dimensions differ");
    const sha256 = createHash("sha256").update(png).digest("hex");
    const name = themeToStage ? id + ".png" : theme + "-" + id + ".png";
    if (themeToStage) await writeFile(resolve(directory, name), png, { flag: "wx" });
    else await Bun.write(resolve(directory, name), png);
    artifacts.push({theme, id, width, height, bytes: png.length, sha256});
  }
  if (themeToStage) await writeFile(resolve(directory, ".ready"), "", { flag: "wx" });
}

if (!themeToStage && artifacts[0].sha256 === artifacts[panels.length].sha256) throw new Error("Theme did not change panel bytes");
console.log(JSON.stringify(artifacts, null, 2));
