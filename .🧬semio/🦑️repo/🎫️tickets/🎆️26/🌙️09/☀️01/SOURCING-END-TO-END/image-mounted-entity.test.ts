import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./image-mounted-entity.json";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json";
import { createNativeImageDarwinReclaimPortV1, nativeImageMountedEntityV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import { IMAGE_DETACH_PROTOCOL_V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/💿️image-detach/🟦️.ts";

test("the exact image entity is uniquely bound to its whole device and mount", () => {
  const image = "/i/fixed.dmg", whole = "/dev/disk7", mount = "/m";
  const rows = fixture.rows;
  const valid = new Ajv().compile(schema.definitions.NativeImageMountedEntity);
  for (const row of rows) expect(valid(row)).toBe(true);
  expect(valid({ ...rows[0], device: "/dev/not-a-disk" })).toBe(false);
  const db = new Database(":memory:");
  db.run("create table entity(image text, wholeDevice text, mount text, device text)");
  const insert = db.prepare("insert into entity values(?,?,?,?)");
  for (const row of rows) insert.run(row.image, row.wholeDevice, row.mount, row.device);
  for (const [i, w, m] of fixture.queries) {
    const matches = db.query("select device from entity where image=? and wholeDevice=? and mount=?").all(i, w, m) as {device: string}[];
    expect(nativeImageMountedEntityV1(rows, i!, w!, m!)).toEqual(matches.length === 1 ? matches[0]!.device : null);
  }
  expect(nativeImageMountedEntityV1([...rows, rows[0]!], image, whole, mount)).toBeNull();
  db.close();
});

for (const scenario of ["changed-image", "changed-slice", "reused-mount", "protected"] as const) test(`refuses ${scenario} before volume unmount`, async () => {
  const protectedRow = IMAGE_DETACH_PROTOCOL_V1.protected[0]!;
  const point = scenario === "protected" ? "/" + [...protectedRow.parent, protectedRow.mounts[0]!].join("/") : "/m";
  const image = "/i/fixed.dmg";
  let infos = 0, mountReads = 0;
  const commands: string[] = [];
  const port = createNativeImageDarwinReclaimPortV1({ image, cwd: "/", quiescent: true, holders: async () => 0, run: async (program, args) => {
    if (args[0] === "info") {
      infos++;
      const currentImage = scenario === "changed-image" && infos > 3 ? "/i/other.dmg" : image;
      const slice = scenario === "changed-slice" && infos > 3 ? "/dev/disk8s1" : "/dev/disk7s1";
      return `<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array><dict><key>image-path</key><string>${currentImage}</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk7</string></dict><dict><key>dev-entry</key><string>${slice}</string><key>mount-point</key><string>${point}</string></dict></array></dict></array></dict></plist>`;
    }
    if (program === "/sbin/mount") { mountReads++; return `${scenario === "reused-mount" ? "/dev/disk8s1" : "/dev/disk7s1"} on ${point} (apfs, local)\n`; }
    commands.push(args.join(" "));
    throw Error("busy");
  }});
  const device = await port.attachedDevice();
  await expect(port.detach(device!)).rejects.toThrow();
  if (scenario === "changed-image" || scenario === "changed-slice") expect(infos).toBeGreaterThan(3);
  if (scenario === "reused-mount") expect(mountReads).toBe(1);
  expect(commands.some(command => command.startsWith("unmount"))).toBe(false);
});
