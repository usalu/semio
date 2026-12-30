/** 🏗️ Packages only the successfully built Lowpoly example browser component. */
import * as fs from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
const ticket = import.meta.dir;
const root = ticket.split("/.🧬semio/")[0]!;
const laneName = Bun.argv[4] ?? "k";
if (!/^[a-z]$/u.test(laneName) || laneName === "p") throw new Error("Unknown prototype candidate lane");
const candidate = resolve(ticket, "🗑️generated", laneName);
const lane = resolve(ticket, "🗑️generated/stage-lane.txt");
const wasm = "/Users/ueli/.lp/target/wasm32-wasip2/debug/semio_hub_lowpoly_component.wasm";
const moduleDirectory = "/Users/ueli/.lp/stage/.cache/b/p/m/browser/prototype/modules/💠️lowpoly";
const published = resolve(moduleDirectory, "semio_hub_lowpoly_component.core.wasm");
const started = Number(Bun.argv[2]);
const reuse = Bun.argv[3] === "reuse";
if (!Number.isFinite(started)) throw new Error("Missing browser build start");
for (;;) {
    const rows = fs.readFileSync(lane, "utf8").split("\n").filter(line => line.startsWith("examples-resumed "));
    const exit = rows.at(-1)?.match(/^examples-resumed EXIT (\d+)/u);
    if (exit) {
        if (exit[1] !== "0") throw new Error(rows.at(-1));
        if (fs.statSync(wasm).mtimeMs < started) throw new Error("The browser component predates this build");
        break;
    }
    if (Date.now() - started > 35 * 60 * 1000) throw new Error("The coordinated build exceeded the publication wait window");
    await Bun.sleep(3000);
}
const hash = async (path: string) => {
    const digest = createHash("sha256");
    for await (const chunk of fs.createReadStream(path)) digest.update(chunk);
    return digest.digest("hex");
};
const componentHash = await hash(wasm);
console.log("New component SHA-256", componentHash);
let pinned: string | undefined;
if (reuse) {
    const receipt = JSON.parse(fs.readFileSync(resolve(moduleDirectory, "🧾️receipt.json"), "utf8"));
    if (receipt.pluginId !== "lowpoly" || receipt.profile !== "prototype" || receipt.wasmSha256 !== componentHash || receipt.wasmBytes !== fs.statSync(wasm).size) {
        throw new Error("The published prototype receipt differs from the completed build");
    }
    pinned = await hash(published);
    console.log("Reusing verified published primary core", pinned);
}
const managed = { ...process.env };
delete managed.SEMIO_HOST_CAPACITY;
const result = Bun.spawn(["/bin/zsh", resolve(ticket, "stage-site.sh"), reuse ? moduleDirectory : wasm, candidate], {
    cwd: root, env: { ...managed, MIN_DISK_GIB: "10", SEMIO_LANGUAGE: "en" }, stdin: "ignore", stdout: "inherit", stderr: "inherit",
});
for (const signal of ["SIGTERM", "SIGINT"] as const) process.on(signal, () => result.kill(signal));
const code = await result.exited;
if (code !== 0) process.exit(code);
const guestHash = await hash(published);
if (pinned !== undefined && guestHash !== pinned) throw new Error("The staged browser component changed during packaging");
const check = Bun.spawn(["repo","tools","exec","--light","bun","--",resolve(ticket,"lowpoly-check-pages.ts"),candidate,
    "--surface-sha256=ff1900a3906f43cd467ff0b44515cfc024fdc58309d6ab2df93f9086b07ea918","--guest-sha256="+guestHash],{
    env:{...process.env,SEMIO_LANGUAGE:"en",SEMIO_HOST_CAPACITY:"off"},stdout:"inherit",stderr:"inherit",
});
process.exit(await check.exited);
