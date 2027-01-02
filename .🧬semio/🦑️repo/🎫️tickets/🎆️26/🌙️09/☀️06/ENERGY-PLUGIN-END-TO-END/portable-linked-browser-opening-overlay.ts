import { resolve } from "node:path";

function stage(file: string, ...args: string[]): Record<string, string> {
  const script = resolve(import.meta.dir, file);
  const preview = Bun.spawnSync(["repo", "tools", "exec", "--light", "python3", "--", script, "--test-overlay", ...args], {env:{...process.env, SEMIO_LANGUAGE:"en"}, stdout:"pipe", stderr:"pipe"});
  if (preview.exitCode !== 0) throw new Error(preview.stderr.toString());
  const source = preview.stdout.toString().split("\n").find(row => row.startsWith("{"));
  if (!source) throw new Error("Missing staged source response");
  return JSON.parse(source);
}

const full = process.env.SEMIO_LINKED_BROWSER_FULL_OVERLAY === "1";
const scope = full ? stage("portable-browser-bind-scope.py") : {};
const sources = {...stage("portable-linked-browser-opening.py", ...(full ? ["--complete"] : [])), ...scope};
const staged = new Map(Object.entries(sources).map(([path, text]) => [resolve(path).normalize("NFC"), text]));
const literals = [...staged.keys()].map(path => Array.from(path, point => "\\u{" + point.codePointAt(0)!.toString(16) + "}").join(""));
const filter = new RegExp("^(?:" + literals.join("|") + ")$", "u");
Bun.plugin({name:"staged linked browser opening", setup(build) {
  build.onLoad({filter}, ({path}) => ({contents:staged.get(path.normalize("NFC"))!, loader:path.endsWith(".tsx") ? "tsx" : "ts"}));
}});
