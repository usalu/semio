import { join, normalize } from "node:path";

const [root, port] = [process.argv[2], Number(process.argv[3])];
Bun.serve({
  hostname: "127.0.0.1",
  port,
  async fetch(request) {
    const path = normalize(decodeURIComponent(new URL(request.url).pathname)).replace(/^(\.\.[/\\])+/, "");
    const file = Bun.file(join(root, path.endsWith("/") ? path + "index.html" : path));
    return (await file.exists()) ? new Response(file) : new Response("not found", { status: 404 });
  },
});
