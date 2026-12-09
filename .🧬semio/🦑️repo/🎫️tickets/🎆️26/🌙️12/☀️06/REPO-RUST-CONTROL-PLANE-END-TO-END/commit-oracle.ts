import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const commit = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/📝️commit";
const RealDate = Date;
class FixedDate extends RealDate {
  constructor(...args: unknown[]) {
    if (args.length === 0) super(2026, 11, 6, 10, 0, 0);
    else super(...(args as [number]));
  }
  static override now(): number {
    return new RealDate(2026, 11, 6, 10, 0, 0).getTime();
  }
}
(globalThis as { Date: unknown }).Date = FixedDate;

const { buildCommitMessage } = await import(join(commit, "🔀️run-commit/🟦️.ts"));
const { buildMicroCommitMessage } = await import(join(commit, "📄️prepared-message/🟦️.ts"));
const { parseCommitBundleBody } = await import(join(commit, "📜️body/🟦️.ts"));
const { createDefaultMetricsRunner } = await import(join(commit, "📊️metrics/💾️scan/🟦️.ts"));

const contributor = { alias: "ueli", emoji: "🐙️", name: "Ueli", email: "u@example.com", emails: [] };
const base = { "README.md": "readme\n" };
const commits = [
  { subject: "🐙️ueli🎆️26🌙️12☀️05🚩️1", body: "🎆️26🌙️12☀️05⏰️10⌚️00⏱️00", files: { "framework/core/a.ts": "l1\nl2\nl3\n", "framework/core/data.json": '{"a":1,"b":2}\n', "framework/core/tool.py": "x = 1\ny = 2\n", "ui/button/b.rs": "fn b() {}\nfn c() {}\n", "ui/button/readme.md": "# button\ntext\n" } },
  { subject: "🐙️ueli🎆️26🌙️12☀️06🚩️2", body: "🎆️26🌙️12☀️06⏰️09⌚️00⏱️00", files: { "framework/core/a.ts": "l1\nl2\nl3\nl4\nl5\n", "ui/button/c.rs": "fn d() {}\n", "framework/core/tool.py": "x = 1\ny = 2\nz = 3\n" } },
];
const body = "🏘️framework🧰️core\n🎆️26🌙️12☀️05\n🧪️add core files\n🎆️26🌙️12☀️06\n🚀extend core\n\n🖱️ui🧩️button\n🎆️26🌙️12☀️05\n🔥add button\n🎆️26🌙️12☀️06\n🔥add rust button\n";
const staged = { files: { "framework/core/a.ts": "l1\nl2\nl3\nl4\nl5\nl6\n", "framework/core/z.ts": "z1\nz2\n" }, bullets: ["🧪️tweak core", "🚀add z"] };

const git = (cwd: string, ...args: string[]): string => execFileSync("git", ["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", "-c", "user.name=t", "-c", "user.email=u@example.com", ...args], { cwd, encoding: "utf8", env: { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" } }).trim();
const put = (root: string, files: Record<string, string>): void => {
  for (const [path, text] of Object.entries(files)) {
    const target = join(root, ...path.split("/"));
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
  }
};

const root = realpathSync(mkdtempSync(join(tmpdir(), "commit-oracle-")));
try {
  git(root, "init", "-q", "-b", "⛳️wip");
  put(root, base);
  git(root, "add", "-A");
  git(root, "commit", "-q", "-m", "base");
  git(root, "commit", "-q", "--allow-empty", "-m", "🐙️ueli🎆️26🌙️12☀️04🔀️");
  const wip = git(root, "rev-parse", "HEAD");
  for (const item of commits) {
    put(root, item.files);
    git(root, "add", "-A");
    git(root, "commit", "-q", "-m", item.subject, "-m", item.body);
  }
  const bundles = parseCommitBundleBody(body);
  const runner = createDefaultMetricsRunner();
  const commitMessage = buildCommitMessage(root, contributor, bundles, wip, "HEAD", runner, new FixedDate());
  put(root, staged.files);
  git(root, "add", "-A");
  rmSync(join(root, ".git", "compose-metrics-cache.json"), { force: true });
  const microMessage = buildMicroCommitMessage(root, contributor, staged.bullets, runner);
  const fixture = { version: 1, contributor, branch: "⛳️wip", base, wipSubject: "🐙️ueli🎆️26🌙️12☀️04🔀️", commits, body, staged, now: [2026, 12, 6, 10, 0, 0], expected: { commitMessage, microMessage } };
  writeFileSync(process.argv[2]!, JSON.stringify(fixture, null, 2) + "\n");
} finally {
  rmSync(root, { recursive: true, force: true });
}
