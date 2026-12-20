/** 🗜️ Reclaims unused backing blocks from the idle local Procedural cache volume after its generated Cargo target was removed. */
import { mkdir, stat, statfs } from "node:fs/promises";
import { homedir } from "node:os";

const mount = "/Volumes/SemioProcCS";
const image = `${homedir()}/Library/Caches/semio/proc-volume/procedural-case-sensitive.sparseimage`;
const hdiutil = "/usr/bin/hdiutil";
const diskutil = "/usr/sbin/diskutil";

type Attachment = { image: string; device: string; mount: string };

async function measure() {
  const [file, host] = await Promise.all([stat(image), statfs(".")]);
  return { imageMiB: Math.round(file.blocks / 2048), hostFreeMiB: Math.floor(host.bavail * host.bsize / 1048576) };
}

async function run(command: string, args: string[], capture = false): Promise<string> {
  const process = Bun.spawn([command, ...args], { stdout: capture ? "pipe" : "inherit", stderr: "inherit" });
  const result = await Promise.all([process.exited, capture ? new Response(process.stdout as ReadableStream).text() : ""]);
  if (result[0] !== 0) throw Error(`${command} ${args[0]} exited ${result[0]}`);
  return result[1];
}

function attachments(info: string): Attachment[] {
  return info.split("================================================").flatMap(record => {
    const path = record.match(/^image-path\s*:\s*(.+)$/m)?.[1];
    const device = record.match(/^\/dev\/disk[0-9]+(?=\s+GUID_partition_scheme)/m)?.[0];
    const target = record.match(/^(?:\/dev\/disk[0-9]+s[0-9]+)\s+[^\s]+\s+(\/Volumes\/[^\n]+)$/m)?.[1];
    return path && device && target ? [{ image: path.trim(), device, mount: target.trim() }] : [];
  });
}

function assertIdle(target: string) {
  const status = Bun.spawnSync(["/usr/sbin/lsof", "-n", "-P", "+f", "--", target]);
  if (status.stdout.toString().trim() || status.stderr.toString().trim()) throw Error(`The volume is busy or could not be inspected: ${target}`);
}

const open = attachments(await run(hdiutil, ["info"], true));
const outer = open.find(entry => entry.image === image && entry.mount === mount);
const children = open.filter(entry => entry.image.startsWith(mount + "/"));
if (!outer || children.length !== 5 || !children.every(entry => {
  const match = entry.image.match(/^\/Volumes\/SemioProcCS\/state\/b\/(l|o|d|t|p)\/fixed\.dmg$/);
  return match && entry.mount === `${mount}/state/b/${match[1]}/m`;
})) throw Error("Unexpected Procedural disk attachments");

for (const child of children) assertIdle(child.mount);
const before = await measure();
const detached: Attachment[] = [];
try {
  for (const attachment of [...children, outer]) {
    assertIdle(attachment.mount);
    await run(diskutil, ["eject", attachment.device]);
    detached.push(attachment);
  }
  await run(hdiutil, ["compact", image, "-puppetstrings"]);
} finally {
  const errors: unknown[] = [];
  for (const attachment of detached.reverse()) {
    try {
      if (attachment.image === image) {
        const restored = await run(hdiutil, ["attach", attachment.image, "-nobrowse"], true);
        if (!restored.split("\n").some(line => line.endsWith("\t" + mount))) throw Error("The Procedural image remounted at an unexpected path");
      } else {
        await mkdir(attachment.mount, { recursive: true });
        await run(hdiutil, ["attach", attachment.image, "-nobrowse", "-mountpoint", attachment.mount]);
      }
    } catch (error) {
      errors.push(error);
    }
  }
  if (errors.length > 0) throw new AggregateError(errors, "Failed to restore one or more original mount points");
}
console.log({ before, after: await measure() });
