const input = await new Response(Bun.stdin.stream()).text();
console.log(JSON.stringify({
 args: process.argv.slice(2),
 cwd: process.cwd(),
 runtime: Bun.version,
 input,
 marker: process.env.SEMIO_SCRIPT_PROBE,
 cache: process.env.BUN_RUNTIME_TRANSPILER_CACHE_PATH,
 path: process.env.PATH ?? process.env.Path,
}));
if (process.argv.includes("--exit")) process.exit(27);
export {};
