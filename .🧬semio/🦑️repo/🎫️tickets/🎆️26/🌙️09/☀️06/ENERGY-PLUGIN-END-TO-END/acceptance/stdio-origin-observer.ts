import {readFileSync, readdirSync} from "node:fs";
import type {IncomingMessage, Server, ServerResponse} from "node:http";
import {join} from "node:path";

export const DEFERRED_STDIO_CHECKS = [
  "Stdio cores stay deferred until EPW selection",
  "EPW selection requests the binary core from the origin",
] as const;

/** 🧭️ Resolves the selected release's exact Stdio core paths, including small unlisted files. */
export function stdioCorePaths(folder: string) {
  const release = JSON.parse(readFileSync(join(folder, "release.json"), "utf8")) as {trees: string[]};
  const trees = release.trees.filter(tree => /^\/🔌️plugin-modules\.[0-9a-f]{16}\/$/u.test(tree));
  if (trees.length !== 1) throw Error("Expected exactly one selected plugin tree");
  const all = new Set<string>(), binary = new Set<string>();
  for (const owner of ["🗄️stdio", "🔢️stdio-binary"]) {
    const directory = join(folder, trees[0].slice(1), owner);
    const names = readdirSync(directory, {withFileTypes: true})
      .filter(entry => entry.isFile() && /\.core[^/]*\.wasm(?:\.gz\.bin)?$/u.test(entry.name))
      .map(entry => `${trees[0]}${owner}/${entry.name}`);
    if (!names.length) throw Error(`Missing Stdio core in ${owner}`);
    for (const name of names) {
      all.add(name);
      if (owner === "🔢️stdio-binary") binary.add(name);
    }
  }
  return {all, binary};
}

/** 🌦️ Checks for a selected binary core after the first EPW selection on a fresh origin. */
export function hasDeferredStdioBinaryRequest(paths: readonly string[] | undefined, beforeImport: number, binary: ReadonlySet<string>): boolean {
  return beforeImport === 0 && (paths?.some(path => binary.has(path)) ?? false);
}

/** 🔎️ Observes exact origin paths, including service-worker requests. */
export function observeStdioRequests(server: Server, cores: ReadonlySet<string>) {
  const paths: string[] = [], completed: string[] = [];
  const request = (message: IncomingMessage, response: ServerResponse) => {
    try {
      const path = decodeURIComponent(new URL(message.url ?? "/", "http://127.0.0.1").pathname);
      if (!cores.has(path)) return;
      paths.push(path);
      if (message.method === "GET") response.once("finish", () => {
        if (response.statusCode === 200) completed.push(path);
      });
    } catch {}
  };
  server.on("request", request);
  return {paths, completed, close: () => server.off("request", request)};
}
