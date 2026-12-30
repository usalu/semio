/** 🦊️ Exercises the production gallery in installed Firefox through the existing BiDi witness. */
import { join } from "node:path";
import { mkdir } from "node:fs/promises";
import fixture from "./🧫️gallery.json";

const [executable] = process.argv.slice(2);
if (!executable) throw Error("Provide the installed Firefox executable");
const output = join(import.meta.dir, "🗑️generated", "54-gallery-firefox-bidi");
await mkdir(output, { recursive: true });
const built = await Bun.build({ entrypoints: [join(import.meta.dir, "📜️gallery-mount.tsx")], target: "browser" });
if (!built.success) throw Error(built.logs.join("\n"));

const html = `<!doctype html><meta charset="utf-8"><title>Remodel gallery</title>
<div id="root"></div><script type="module">
import "/gallery.js";
const cases = ${JSON.stringify(fixture.keyboard)};
const gallery = document.getElementById("root");
const check = () => {
  const grid = gallery.querySelector("ul");
  if (!grid) return;
  const buttons = [...grid.querySelectorAll("button")];
  for (const { columns, start, keys, focused } of cases) {
    grid.style.display = "grid";
    grid.style.gridTemplateColumns = "repeat(" + columns + ", 1fr)";
    buttons[start].focus();
    for (const [index, key] of keys.entries()) {
      document.activeElement.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
      if (document.activeElement !== buttons[focused[index]]) throw Error("Unexpected gallery focus after " + key);
    }
  }
  if (gallery.dataset.activations) throw Error("Gallery focus changes activated a photo");
  observer.disconnect();
  document.body.dataset.semioOsReady = "true";
};
const observer = new MutationObserver(check);
observer.observe(gallery, { childList: true });
check();
</script>`;
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    if (new URL(request.url).pathname === "/gallery.js") return new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } });
    return new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } });
  },
});
try {
  const check = Bun.spawn([process.execPath, join(import.meta.dir, "🧪️firefox-smoke.mjs"), executable, server.url.href, output],
    { stdin: "ignore", stdout: "inherit", stderr: "inherit" });
  if (await check.exited !== 0) throw Error("Firefox did not complete the gallery focus witness");
} finally {
  server.stop(true);
}
