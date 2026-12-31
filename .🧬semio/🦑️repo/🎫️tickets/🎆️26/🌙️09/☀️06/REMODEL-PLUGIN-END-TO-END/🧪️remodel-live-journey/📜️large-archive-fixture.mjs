/** 📎️ Loads the exact public-exported large backup recorded by its preparation journey. */
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";

/** 🧳️ Checks both the portable and canonical bytes against the preparation receipt. */
export async function makeLargeArchiveBackupV1() {
  const receiptPath = process.env.SEMIO_REMODEL_LARGE_RECEIPT;
  if (!receiptPath) throw Error("Set SEMIO_REMODEL_LARGE_RECEIPT to a completed public preparation report");
  {
    const report = JSON.parse(await readFile(receiptPath, "utf8"));
    const proof = report.steps?.find(row => row.id === "shell-large-archive-prepare" && row.status === "passed")?.details;
    if (!proof || !/^[a-f0-9]{64}$/.test(proof.sha256 ?? "") || !/^[a-f0-9]{64}$/.test(proof.canonicalSha256 ?? "") ||
        proof.before?.photos !== 36 || !proof.before?.results?.[0]?.includes("250000 vertices, 498002 triangles") ||
        !Number.isSafeInteger(proof.canonicalBytes) || proof.canonicalBytes <= 8388608 || !Number.isSafeInteger(proof.portableBytes)) {
      throw Error("The generated large archive has no valid preparation receipt");
    }
    const buffer = await readFile(join(dirname(receiptPath), "large-composite.semio-archive"));
    if (buffer.subarray(0, 8).toString("ascii") !== "SEMIOAP1" || buffer.length !== proof.portableBytes ||
        buffer.readBigUInt64BE(8) !== BigInt(proof.canonicalBytes) || proof.canonicalBytes > buffer.length - 16 ||
        createHash("sha256").update(buffer).digest("hex") !== proof.sha256 ||
        createHash("sha256").update(buffer.subarray(16, 16 + proof.canonicalBytes)).digest("hex") !== proof.canonicalSha256) {
      throw Error("The generated large archive differs from its preparation receipt");
    }
    return { name: "large-composite.semio-archive", mimeType: "application/octet-stream", buffer,
      receipt: { sha256: proof.canonicalSha256, portableSha256: proof.sha256, bytes: proof.canonicalBytes, photos: 36, vertices: 250000, triangles: 498002 } };
  }
}
