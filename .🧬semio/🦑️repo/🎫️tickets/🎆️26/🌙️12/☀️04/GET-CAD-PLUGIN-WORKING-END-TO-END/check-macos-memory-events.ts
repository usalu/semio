if (process.platform !== "darwin") throw Error("macOS unified log required");

const pages = Bun.spawnSync(["/usr/sbin/sysctl", "-n", "hw.pagesize"], {stderr:"ignore"});
const pageBytes = pages.exitCode === 0 ? Number(pages.stdout.toString().trim()) : null;
const [start = "2026-12-17 04:40:00", end = "2026-12-17 04:48:00"] = process.argv.slice(2);
const clock = /^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}$/u;
if (!clock.test(start) || !clock.test(end) || end <= start) throw Error("A bounded local time range is required");
const predicate = [
  '(process == "kernel" OR process == "runningboardd" OR process == "loginwindow" OR process == "launchservicesd" OR process == "SystemUIServer" OR process == "UserNotificationCenter" OR process == "WindowServer")',
  '((eventMessage CONTAINS[c] "out of application memory") OR (eventMessage CONTAINS[c] "memory pressure") OR (eventMessage CONTAINS[c] "memorystatus") OR (eventMessage CONTAINS[c] "jetsam") OR (eventMessage CONTAINS[c] "paging space") OR (eventMessage CONTAINS[c] "Codex"))',
].join(" AND ");
const log = Bun.spawn([
  "/usr/bin/log", "show", "--style", "compact", "--start", start,
  "--end", end, "--predicate", predicate,
], {stdout:"pipe", stderr:"ignore"});
let timedOut = false;
let data = "";
let matches = 0;
const events = {
  codexMemory: {pattern: /(?=.*(?:codex|com\.openai))(?=.*(?:memorystatus|paging|suspend|sigstop|paus|memor.*pressure))/iu, limit: 18, lines: [] as string[], count: 0},
  unhealthy: {pattern: /system is unhealthy|compressor_exhausted/iu, limit: 5, lines: [] as string[], count: 0},
  noPaging: {pattern: /no paging space|out of application memory/iu, limit: 14, lines: [] as string[], count: 0},
  managedKilled: {pattern: /(?=.*(?:memorystatus|jetsam))(?=.*(?:kill|suspend))(?=.*(?:\[(?:13404|14530|3466)\]|pid (?:13404|14530|3466)\b|\[(?:repo|bun)\]))/iu, limit: 10, lines: [] as string[], count: 0},
};
const timer = setTimeout(() => { timedOut = true; log.kill(); }, 12000);
try {
  for await (const chunk of log.stdout.pipeThrough(new TextDecoderStream())) {
    data += chunk;
    for (let stop = data.indexOf("\n"); stop !== -1; stop = data.indexOf("\n")) {
      const line = data.slice(0, stop);
      data = data.slice(stop + 1);
      if (!/^\d{4}-\d{2}-\d{2}\s/u.test(line)) continue;
      matches++;
      for (const event of Object.values(events)) {
        if (!event.pattern.test(line)) continue;
        if (event.count++ < event.limit) event.lines.push(line.slice(0, 420));
      }
    }
    if (data.length > 32768) data = "";
  }
  console.log(JSON.stringify({
    exit: await log.exited,
    timedOut,
    matches,
    pageBytes,
    events: Object.fromEntries(Object.entries(events).map(([name, {count, lines}]) => [name, {count, lines}])),
  }));
} finally {
  clearTimeout(timer);
}
