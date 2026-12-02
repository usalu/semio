import { session } from "../../../🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/e2e-harness";

const locale = process.argv[2] === "de" ? "de" : "en";
const run = await session(locale, "http://127.0.0.1:6073/", new URL("./🗑️generated/", import.meta.url).pathname);
try {
  await run.boot();
  const program = await run.waitFor(30_000, () => run.page.evaluate(() => (window as any).__semioOsCatalogProbe?.programs?.find((p: any) => p.appId === "s.stdio.txt@utf-8/*#editor")));
  run.record("catalog", !!program, JSON.stringify(program));
  if (program) {
    const opened = await run.spawnFromPalette("txt", `spawn.${program.pluginId}.${program.appId}`);
    run.record("open", opened.length > 0, JSON.stringify(opened));
    if (opened.length) {
      await run.closeWindows(opened);
      const remaining = await run.windowIds();
      run.record("close", opened.every(id => !remaining.includes(id)), JSON.stringify(remaining));
    }
  }
  run.record("faults", run.faults.length === 0, JSON.stringify(run.faults));
  if (run.verdicts.some(v => v.status === "fail")) process.exitCode = 1;
} finally {
  await run.browser.close();
}
