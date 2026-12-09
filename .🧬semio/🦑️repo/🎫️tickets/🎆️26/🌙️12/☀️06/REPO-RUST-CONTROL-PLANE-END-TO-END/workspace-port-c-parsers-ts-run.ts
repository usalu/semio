/** 🪞️ Oracle runner: runs the TypeScript parser projection exactly as `schema parsers <command>` does (same arguments, same output) without the script envelope. */
const LIB = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🪞️parser-projection/🟦️.ts";
const { checkParsers, parseProjectionArguments, projectParsers, renderParserCheck, renderProjectionReport } = await import(LIB);
const root = process.env.PARSERS_ROOT ?? "/Users/ueli/Documents/semio";
const args = process.argv.slice(2);
const options = parseProjectionArguments(root, args);
if (options.command === "apply" && !options.closing && options.replace.size === 0 && options.restate.size === 0 && options.distribute.length === 0 && !options.all) throw new Error("[schema parsers] apply without --closing, --replace, --restate or --distribute would project every undeclared export in every format; pass --all to do that on purpose.");
let seen = 0;
const onProgress = (module: string): void => { seen += 1; if (seen % 250 === 0) console.error(`[schema parsers] ${seen} modules, at ${module}`); };
if (options.command === "check") {
  const check = checkParsers({ root, onProgress, scopes: args.includes("--under") ? [options.under] : undefined });
  process.stdout.write(renderParserCheck(check));
  if (!check.ok) process.exitCode = 1;
} else process.stdout.write(renderProjectionReport(projectParsers({ ...options, onProgress })));
