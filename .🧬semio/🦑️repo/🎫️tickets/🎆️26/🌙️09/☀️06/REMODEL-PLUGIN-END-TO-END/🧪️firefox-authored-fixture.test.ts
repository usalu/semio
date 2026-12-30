import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { gzipSync } from "node:zlib";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { servePagesV1 } from "./📜️pages-server.mjs";
import { validateJourneyEvidenceV1 } from "./📜️verify-remodel-local-site.mjs";
import fixture from "./🔣️local-site-audit.json" with { type: "json" };
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const put = async (root: string, path: string, data: string | Uint8Array) => { await mkdir(dirname(join(root, path)), { recursive: true }); await writeFile(join(root, path), data); };

test("Firefox BiDi binds synthetic authored core, pins and Examples interactions", async () => {
  const root = await mkdtemp(join(import.meta.dir, "🗑️generated/fa-"));
  const source = join(root, "s"), candidate = join(root, "p"), output = join(root, "o"), auditPath = join(root, "audit.json");
  const wasm = Buffer.from(fixture.plainHex, "hex"), coreHash = hash(wasm);
  let server: ReturnType<typeof servePagesV1> | undefined;
  try {
    await put(source, "index.html", `<html><body><script type="module" src="/app.js"></script></body></html>`);
    await put(source, "favicon.ico", new Uint8Array());
    await put(source, "404.html", "missing");
    await put(source, fixture.core, gzipSync(wasm));
    await put(source, "app.js", `const p=document.createElement("button"); p.id="playground.navbar.fixture"; p.setAttribute("role","combobox"); p.dataset.commitSequence="0"; p.textContent="No example"; document.body.setAttribute("data-semio-os-ready",""); document.body.append(p); p.onkeydown=e=>{if(e.key!=="Enter")return; for(const name of ["No example","Demo","Demo Session","Synthetic Orbit"]){const o=document.createElement("button");o.setAttribute("role","option");o.textContent=name;o.onclick=()=>{p.textContent=name;p.dataset.commitSequence=String(Number(p.dataset.commitSequence)+1);document.querySelectorAll("[role=option]").forEach(x=>x.remove());};document.body.append(o);}};`);
    await packStaticSite({ source, out: candidate, splitAboveBytes: 1, partBytes: 11 });
    const receipt = Buffer.from("synthetic receipt"), manifest = await readFile(join(candidate, "semio-site.json"));
    await writeFile(join(candidate, ".semio-site.json"), receipt);
    const audit = { candidateReceiptSha256: hash(receipt), runtimeManifestSha256: hash(manifest), core: { path: fixture.core, format: "split-gzip", bytes: wasm.length, sha256: coreHash } };
    await writeFile(auditPath, JSON.stringify(audit));
    server = servePagesV1(candidate);
    const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "🧪️firefox-smoke.mjs"), "/Applications/Firefox.app/Contents/MacOS/firefox", server.url.href, output, "0", auditPath], { env: { ...process.env, SEMIO_REMODEL_EXPECTED_CORE_SHA256: coreHash }, stdout: "pipe", stderr: "pipe" });
    const [exit, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
    expect({ exit, stdout, stderr }).toMatchObject({ exit: 0 });
    const report = JSON.parse(await readFile(join(output, "report.json"), "utf8"));
    validateJourneyEvidenceV1(report, { audit, origin: server.url.href, browser: "firefox", steps: ["shell-canonical-examples"] });
    expect(report.examples.selected.name).toBe("Demo Session");
    expect(report.examples.empty.name).toBe("No example");
  } finally { await server?.stop(true); await rm(root, { recursive: true, force: true }); }
}, 60000);
