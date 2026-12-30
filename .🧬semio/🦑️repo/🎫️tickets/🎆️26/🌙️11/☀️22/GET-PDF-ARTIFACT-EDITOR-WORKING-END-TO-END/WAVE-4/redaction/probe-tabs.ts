/** 🪟️ One queued run over two served builds: the two-tab proof on the build without the tab fix, then on the build with it, followed
 * by the two-copies case on the latter. */
for (const [url, name, ...steps] of [["http://127.0.0.1:6276/", "base", "tabs"], ["http://127.0.0.1:6277/", "fixed", "tabs", "twice"]]) {
  console.log(`TIMING probe site ${name}`);
  await Bun.spawn([process.execPath, `${import.meta.dir}/probe-stored.ts`, ...steps], { env: { ...process.env, PDF_PANE_URL: url, PDF_JOURNEY_OUT: `rd-tabs-${name}` }, stdout: "inherit", stderr: "inherit" }).exited;
}
export {};
