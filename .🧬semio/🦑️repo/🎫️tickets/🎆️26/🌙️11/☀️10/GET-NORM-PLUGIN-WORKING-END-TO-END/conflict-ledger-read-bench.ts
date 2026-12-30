import {resolve} from "node:path";
import {statSync} from "node:fs";
const {openConflictsV1}=await import(resolve(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🟦️.ts"));
const root=resolve(process.cwd()),file=resolve(root,".cache/f/conflicts/events.jsonl"),size=statSync(file).size;
const start=performance.now(),first=openConflictsV1(root),middle=performance.now(),second=openConflictsV1(root),end=performance.now();
console.log(JSON.stringify({size,firstMilliseconds:middle-start,secondMilliseconds:end-middle,firstEntries:first.size,secondEntries:second.size,peakRssRaw:process.resourceUsage().maxRSS,rssBytes:process.memoryUsage().rss}));
