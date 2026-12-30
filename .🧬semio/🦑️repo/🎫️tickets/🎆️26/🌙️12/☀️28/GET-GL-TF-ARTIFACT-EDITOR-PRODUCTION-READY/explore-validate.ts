import { readFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { validateBytes } from "gltf-validator";
import { unzipSync } from "fflate";
for (const path of process.argv.slice(2)) {
  let bytes = new Uint8Array(readFileSync(path)), files: Record<string, Uint8Array> = {};
  if (bytes[0] === 0x50 && bytes[1] === 0x4b) { files = unzipSync(bytes); console.log(path, "zip", Object.keys(files)); bytes = files[Object.keys(files).find((n) => n.endsWith(".gltf"))!]!; }
  const report: any = await validateBytes(bytes, { externalResourceFunction: async (uri: string) => files[decodeURIComponent(uri)] ?? new Uint8Array(readFileSync(resolve(dirname(path), decodeURIComponent(uri)))) });
  console.log(path.split("/").at(-1), JSON.stringify({ errors: report.issues.numErrors, warnings: report.issues.numWarnings, messages: report.issues.messages.filter((m: any) => m.severity < 2).slice(0, 8), info: { nodes: report.info?.drawCallCount, triangles: report.info?.totalTriangleCount, anims: report.info?.animationCount, materials: report.info?.materialCount } }));
}
