import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join, resolve } from "node:path";

const server = resolve(import.meta.dir, "../../../🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/📜️pages-server.mjs");
const sha256 = (value: string) => createHash("sha256").update(value).digest("hex");

async function listening(stdout: ReadableStream<Uint8Array>) {
  const reader = stdout.getReader();
  const decoder = new TextDecoder();
  let output = "";
  let timer: ReturnType<typeof setTimeout>;
  const deadline = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error("Pages fixture did not report its port")), 2500);
  });
  try {
    for (;;) {
      const { done, value } = await Promise.race([reader.read(), deadline]);
      if (done) throw new Error("Pages fixture exited before reporting its port");
      output += decoder.decode(value, { stream: true });
      const match = /^PAGES_ORIGIN (http:\/\/127\.0\.0\.1:[1-9]\d*\/)\r?$/mu.exec(output);
      if (match) return match[1]!;
    }
  } finally {
    clearTimeout(timer!);
    reader.releaseLock();
  }
}

test("concurrent journey servers select separate sockets and serve only their own pages", async () => {
  const root = await mkdtemp(join(import.meta.dir, "🗑️generated", "journey-"));
  const processes: { kill(): void; exited: Promise<number> }[] = [];
  try {
    const origins = await Promise.all(["candidate", "installed"].map(async label => {
      const site = join(root, label);
      await mkdir(site);
      const pages = {
        "index.html": `<main>${label}</main>`,
        "404.html": `<main>${label} route missing</main>`,
        "🌐️.html": `<main>${label} direct entry</main>`,
        "worker.js": "export {};",
      };
      const files = await Promise.all(Object.entries(pages).map(async ([path, content]) => {
        await Bun.write(join(site, path), content);
        return { path, bytes: Buffer.byteLength(content), sha256: sha256(content) };
      }));
      const receipt = JSON.stringify({ version: 1, files });
      await Bun.write(join(site, ".semio-site.json"), receipt);
      const proc = Bun.spawn(["repo", "--language=en", "tools", "exec", "--light", "bun", "--", server, site, "0"],
        { stdin: "ignore", stdout: "pipe", stderr: "inherit", env: { ...process.env, SEMIO_SITE_RECEIPT_SHA256: sha256(receipt) } });
      processes.push(proc);
      return { label, origin: await listening(proc.stdout), site };
    }));
    expect(new Set(origins.map(({ origin }) => origin)).size).toBe(2);
    for (const { label, origin, site } of origins) {
      const home = await fetch(origin);
      expect(home.status).toBe(200);
      expect(await home.text()).toContain(`<main>${label}</main>`);
      const direct = await fetch(new URL("/🌐️.html", origin));
      expect(direct.status).toBe(200);
      expect(await direct.text()).toContain(`<main>${label} direct entry</main>`);
      const worker = await fetch(new URL("/worker.js", origin));
      expect(worker.headers.get("content-type")).toBe("text/javascript");
      expect(await worker.text()).toBe("export {};");
      const missing = await fetch(new URL("/missing", origin));
      expect(missing.status).toBe(404);
      expect(await missing.text()).toContain(`<main>${label} route missing</main>`);
      await Bun.write(join(site, "index.html"), `<main>${label.toUpperCase()}</main>`);
      expect((await fetch(origin)).status).toBe(409);
    }
  } finally {
    for (const proc of processes) proc.kill();
    await Promise.all(processes.map(proc => proc.exited));
    await rm(root, { force: true, recursive: true });
  }
});

test("the Pages command rejects a changed receipt before binding", async () => {
  const site = await mkdtemp(join(import.meta.dir, "🗑️generated", "receipt-"));
  try {
    const receipt = JSON.stringify({ version: 1, files: [] });
    await Bun.write(join(site, ".semio-site.json"), receipt + "\n");
    const command = Bun.spawn(["repo", "--language=en", "tools", "exec", "--light", "bun", "--", server, site, "0"],
      { stdin: "ignore", stdout: "pipe", stderr: "pipe", env: { ...process.env, SEMIO_SITE_RECEIPT_SHA256: sha256(receipt) } });
    const timer = setTimeout(() => command.kill(), 2500);
    try {
      const [code, stdout, stderr] = await Promise.all([
        command.exited, new Response(command.stdout).text(), new Response(command.stderr).text(),
      ]);
      expect(code).not.toBe(0);
      expect(stdout).not.toContain("PAGES_ORIGIN ");
      expect(stderr + stdout).toContain("Pages receipt differs from the accepted digest");
    } finally {
      clearTimeout(timer);
      command.kill();
      await command.exited;
    }
  } finally {
    await rm(site, { force: true, recursive: true });
  }
});
