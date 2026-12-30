import assert from "node:assert/strict";
import { proveMountedReactPluginGroupsV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/react.ts";
import groups from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/🔣️.json" with { type: "json" };

const expected = groups.map(({ tag, anchor }) => ({
  tag,
  members: tag === "3d-artifacts" ? [anchor, "stdio-bim"] : [anchor],
}));
const shown = expected.map(group => group.tag === "3d-artifacts" ? { ...group, members: [...group.members, "additional-local-editor"] } : group);
const client = `
for (const row of groups) {
  const section = document.createElement("section");
  section.setAttribute("role", "region");
  section.setAttribute("aria-label", row.tag);
  const status = document.createElement("span");
  status.setAttribute("role", "status");
  status.setAttribute("aria-atomic", "true");
  section.append(status);
  const members = row.members.map(id => {
    const member = document.createElement("span");
    member.textContent = id + " · Available";
    section.append(member);
    return { id, member };
  });
  for (const verb of ["Load", "Reload", "Unload"]) {
    const button = document.createElement("button");
    button.setAttribute("aria-label", verb + " · " + row.tag);
    button.textContent = verb;
    button.onclick = () => {
      fetch("/event?tag=" + encodeURIComponent(row.tag) + "&verb=" + verb);
      status.textContent = "Updating " + row.tag + " · 0 / " + members.length;
      setTimeout(() => {
        for (const { id, member } of members) {
          const unavailable = verb === "Unload" || (incomplete && verb === "Reload" && id === "stdio-bim");
          member.textContent = id + " · " + (unavailable ? "Available" : "Loaded");
        }
        status.textContent = row.tag + " · Completed · " + members.length + " / " + members.length;
      }, 40);
    };
    section.append(button);
  }
  document.body.append(section);
}
`;
const seen: string[] = [];
let incomplete = false;
let firstEvent: (() => void) | undefined;
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const url = new URL(request.url);
    if (url.pathname === "/event") {
      seen.push(url.searchParams.get("tag") + ":" + url.searchParams.get("verb"));
      firstEvent?.();
      return new Response("ok");
    }
    const html = "<!doctype html><meta charset=utf-8><body><script>const groups = " + JSON.stringify(shown)
      + "; const incomplete = " + incomplete + ";" + client + "</script></body>";
    return new Response(html, { headers: { "Content-Type": "text/html" } });
  },
});
try {
  const executablePath = Bun.argv.find(arg => arg.startsWith("--browser-executable="))?.slice("--browser-executable=".length);
  await proveMountedReactPluginGroupsV1(server.url, { executablePath, catalogGroups: expected });
  assert.equal(seen.length, 15);
  for (const { tag } of groups) assert.deepEqual(seen.filter(event => event.startsWith(tag + ":")), [tag + ":Load", tag + ":Reload", tag + ":Unload"]);
  const pre = new AbortController();
  pre.abort();
  await assert.rejects(() => proveMountedReactPluginGroupsV1(server.url, { executablePath, catalogGroups: expected, signal: pre.signal }));
  const controller = new AbortController();
  const began = new Promise<void>(resolve => firstEvent = resolve);
  const pending = proveMountedReactPluginGroupsV1(server.url, { executablePath, catalogGroups: expected, signal: controller.signal });
  await began;
  controller.abort();
  await assert.rejects(() => pending);
  incomplete = true;
  await assert.rejects(() => proveMountedReactPluginGroupsV1(server.url, { executablePath, catalogGroups: expected }), /stdio-bim.*Loaded/u);
  console.log("Chromium verified fifteen group actions, all required catalogue members, an extra local member and cancellation");
} finally {
  await server.stop(true);
}
