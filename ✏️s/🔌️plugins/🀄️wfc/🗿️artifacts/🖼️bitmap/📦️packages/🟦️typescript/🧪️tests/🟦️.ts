/** 📦️ Public bitmap artifact package self-reference. */
import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";

test("unlinked public artifact resolves its own exports in an independent Bun runtime", async () => {
  const manifest = fileURLToPath(new URL("../package.json", import.meta.url));
  const code = [
    "const artifact = await import(Bun.resolveSync(process.argv[1], process.argv[2]));",
    "if (typeof artifact.bitmapSnapshotToSqliteDatabase !== 'function') throw Error('Missing SQLite export');",
    "if (artifact.WFC_BITMAP_DOCUMENT_SCHEMA !== 's.wfc.bitmap') throw Error('Wrong bitmap schema');",
    "console.log('owned-package-self-reference');",
  ].join("\n");
  const child = Bun.spawn([process.execPath, "-e", code, "@semio-tech/wfc-bitmap", manifest], { stdout: "pipe", stderr: "pipe" });
  const [status, output, error] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  expect(status, error).toBe(0);
  expect(output).toBe("owned-package-self-reference\n");
});
