import { lstat, open, realpath, rm, statfs, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const outputs = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const name = "DrawE2E26";
const image = join(outputs, name + ".sparseimage");
const volume = "/Volumes/" + name;
const receipt = join(outputs, name + "-mount.json");

async function command(program: string, args: string[], stdin?: Uint8Array): Promise<Uint8Array> {
  const child = Bun.spawn([program, ...args], { stdin, stdout: "pipe", stderr: "pipe" });
  const [output, error, status] = await Promise.all([
    new Response(child.stdout).bytes(),
    new Response(child.stderr).text(),
    child.exited,
  ]);
  if (status !== 0) throw Error(program + " exited " + status + " " + error.trim());
  return output;
}

async function plist(args: string[]) {
  const xml = await command("/usr/bin/hdiutil", [...args, "-plist"]);
  const json = await command("/usr/bin/plutil", ["-convert", "json", "-o", "-", "--", "-"], xml);
  return JSON.parse(new TextDecoder().decode(json));
}

if (process.platform !== "darwin") throw Error("Darwin validation volume required");
if (process.argv[2] === "attach") {
  for (const path of [image, volume, receipt]) {
    const entry = await lstat(path).catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
    });
    if (entry) throw Error("Fresh isolated Draw path required: " + path);
  }
  const space = await statfs(outputs);
  if (space.bsize * space.bavail < 12 * 2 ** 30) throw Error("Twelve GiB of host space required for the fresh build");
  await command("/usr/bin/hdiutil", ["create", "-type", "SPARSE", "-size", "64g", "-fs", "Case-sensitive APFS", "-volname", name, "-nospotlight", image]);
  const attached = await plist(["attach", "-nobrowse", "-noautoopen", image]);
  const entries = attached["system-entities"] as Record<string, string>[];
  const mount = entries.find(row => row["mount-point"] === volume);
  const device = entries.find(row => /^\/dev\/disk\d+$/.test(row["dev-entry"]))?.["dev-entry"];
  if (!mount || !device) throw Error("Exact isolated volume and backing device required");
  await writeFile(receipt, JSON.stringify({ image: await realpath(image), volume, device }) + "\n", { flag: "wx" });
  const proof = join(volume, "CaseProof");
  const lower = join(volume, "caseproof");
  await (await open(proof, "wx")).close();
  try {
    await (await open(lower, "wx")).close();
    await rm(lower);
  } finally {
    await rm(proof);
  }
  console.log(JSON.stringify({ volume, device, caseSensitive: true }));
} else if (process.argv[2] === "detach") {
  const receiptPath = await Bun.file(receipt).json();
  const attached = (await plist(["info"])).images.find((row: Record<string, unknown>) => row["image-path"] === receiptPath.image);
  const entries = attached?.["system-entities"] as Record<string, string>[] | undefined;
  if (receiptPath.image !== await realpath(image) || receiptPath.volume !== volume || !/^\/dev\/disk\d+$/.test(receiptPath.device) ||
      !entries?.some(row => row["dev-entry"] === receiptPath.device) ||
      !entries.some(row => row["mount-point"] === volume)) throw Error("Exact isolated Draw volume custody required");
  await command("/usr/bin/hdiutil", ["detach", receiptPath.device]);
  console.log(JSON.stringify({ volume, detached: true }));
} else {
  throw Error("Use attach or detach");
}
