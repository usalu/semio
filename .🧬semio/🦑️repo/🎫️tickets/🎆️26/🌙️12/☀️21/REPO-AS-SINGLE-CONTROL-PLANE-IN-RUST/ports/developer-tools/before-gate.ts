/** 🕰️ Preload that loads the bootstrap and fleet-fetch sources as they were before the download gate, in memory only. */
import { plugin } from "bun";
import { readFileSync } from "node:fs";

const without = (text: string, pattern: RegExp, replacement = ""): string => {
  if (!pattern.test(text)) throw new Error(`before-gate: ${pattern} does not match`);
  return text.replace(pattern, replacement);
};

plugin({
  name: "before-download-gate",
  setup(build) {
    build.onLoad({ filter: /(🚀️bootstrap\/🟦️|🛰️fleet-fetch\/🟦️|🦀️rustup\/(📥️bootstrap|📥️installation)\/🟦️)\.ts$/u }, args => {
      let text = readFileSync(args.path, "utf8");
      if (args.path.endsWith("🏗️build/🚀️bootstrap/🟦️.ts")) {
        text = without(text, /^import \{announceDownloadV1,requireDownloadsV1\}.*\n/mu);
        text = without(text, /^ *const missing=\[\{name:"JavaScript".*\n *requireDownloadsV1\(missing\);.*\n/mu);
        console.error("before-gate: bootstrap");
      } else if (args.path.endsWith("🛰️fleet-fetch/🟦️.ts")) {
        text = without(text, /^import \{announceDownloadV1,downloadsOffV1\}.*\n/mu);
        text = without(text, /announceDownloadV1\(\{[^\n]*?\},context\.environment\);(?=response=)/u);
        text = without(text, /,offline=off\|\|downloadsOffV1\(environment\)/u, ",offline=off");
        console.error("before-gate: fleet-fetch");
      }
      if (/🦀️rustup\/(📥️bootstrap|📥️installation)\//u.test(args.path)) {
        text = without(text, /^import \{[^}]*DownloadsV1[^}]*\}.*\n|^import \{[^}]*DownloadV1[^}]*\}.*\n/mu);
        if (args.path.includes("📥️bootstrap/")) text = without(text, /^ if\(!pin\)requireDownloadsV1\(.*\n/mu);
        else {
          text = without(text, /^ requireDownloadsV1\(.*\n/mu);
          text = without(text, /if\(!pinnedManifest\)confirmUnverifiedDownloadV1\(\{[^\n]*?\},store\.environment\);/u);
        }
        console.error("before-gate: rustup");
      }
      return { contents: text, loader: "ts" };
    });
  },
});
