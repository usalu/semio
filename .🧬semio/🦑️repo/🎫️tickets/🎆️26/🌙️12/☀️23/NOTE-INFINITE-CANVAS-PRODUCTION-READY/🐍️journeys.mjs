/** 🧭️ Runs the note journeys against the built site, one fresh browser profile each:
 * `SEMIO_PROBE_URL=http://127.0.0.1:6081/ node 🐍️journeys.mjs [name…]`. `--list` prints the names; `soak` runs only when
 * named. Reports land in `🗑️generated/verify/<journey>/` or `🗑️generated/verify-release/<journey>/` for the release host. */
import { journey, servedSiteIdentity, url } from "./🐍️journey-lib.mjs";
import { editing } from "./🐍️journeys-editing.mjs";
import { shell } from "./🐍️journeys-shell.mjs";
import { large } from "./🐍️journeys-large.mjs";
import { history } from "./🐍️journeys-history.mjs";
import { dialogs } from "./🐍️journeys-dialogs.mjs";
import { guest } from "./🐍️journeys-guest.mjs";
import { reopening } from "./🐍️journeys-reopen.mjs";
import { noteJsonDelivery } from "./🐍️note-json-delivery.mjs";
import { noteTitleCrashRecovery } from "./🐍️note-title-crash-recovery.mjs";
import { archive5000 } from "./🐍️archive-5000.mjs";
import { offlineFreshNavigation } from "./🐍️journeys-offline.mjs";
import { exportCancellation, ordinaryExportCancellation } from "./🐍️export-cancellation.mjs";
import { mediaFileReload } from "./🐍️journeys-media.mjs";
import { releaseJourneyShard, releaseJourneys, releaseUrl } from "./📦️site-evidence.mjs";

const all = { ...shell, ...large, ...history, ...dialogs, ...guest, ...reopening, ...noteJsonDelivery, "media-file-reload": mediaFileReload, "export-cancellation": exportCancellation, "ordinary-export-cancellation": ordinaryExportCancellation, "offline-fresh-navigation": { run: offlineFreshNavigation, optIn: true }, "note-title-crash-recovery": { run: noteTitleCrashRecovery, optIn: true }, "archive-5000": { run: archive5000, optIn: true }, ...Object.fromEntries(Object.entries(editing).map(([name, run]) => [name, { run }])) };
const cli = process.argv.slice(2);
const release = cli[0] === "--release";
let args = cli;
if (release) {
  if (cli.length === 1) args = releaseJourneys;
  else if (cli.length === 3 && cli[1] === "--shard") args = releaseJourneyShard(cli[2]);
  else throw new Error("Use --release or --release --shard N/M");
}

if (args.includes("--list")) console.log(Object.entries(all).map(([name, entry]) => (entry.optIn ? `${name} (opt-in)` : name)).join("\n"));
else {
  const unknown = args.filter((name) => !all[name]);
  if (unknown.length) throw new Error(`unknown journeys: ${unknown.join(", ")}`);
  if (!(await fetch(url).then((response) => response.ok, () => false))) throw new Error(`nothing is served at ${url}`);
  if (release && (url !== releaseUrl || (await servedSiteIdentity(url))?.profile !== "release")) throw new Error(`A release build must be served at ${releaseUrl} before running its browser journeys`);
  const reports = [];
  for (const name of args.length ? args : Object.keys(all).filter((name) => !all[name].optIn)) reports.push(await journey(name, all[name].run, all[name].options));
  console.log(reports.map((report) => `${report.name}: ${report.passed}/${report.passed + report.failed} (${report.faults.length} faults)`).join("\n"));
  process.exitCode = reports.some((report) => report.failed || !report.passed || report.faults.length) ? 1 : 0;
}
