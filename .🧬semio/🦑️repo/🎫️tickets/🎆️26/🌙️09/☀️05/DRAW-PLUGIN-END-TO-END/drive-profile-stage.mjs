/** 🧪 Profiles worker-owned turn wall time in a test-only routed response. */
export function instrumentDrive(source) {
 const changes = [
  ['self.addEventListener("message", async (event) => {', 'let driveProfileSequence = 0;\nself.addEventListener("message", async (event) => {'],
  ["        let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);", `        const driveProfile = {initialPollMs:0, pollMs:0, pollCount:0, yieldMs:0, yieldCount:0};
        let driveProfileAt = performance.now();
        let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);
        driveProfile.initialPollMs = performance.now() - driveProfileAt;`],
  ["          await driveYield();", `          driveProfileAt = performance.now();
          await driveYield();
          driveProfile.yieldMs += performance.now() - driveProfileAt;
          driveProfile.yieldCount++;`],
  ["          result = await actor.api.poll([], undefined, undefined, msg.budget);", `          driveProfileAt = performance.now();
          result = await actor.api.poll([], undefined, undefined, msg.budget);
          driveProfile.pollMs += performance.now() - driveProfileAt;
          driveProfile.pollCount++;`],
  [`        timings.guestLeftAtEpochMs = hopEpochNow();
        timings.drivePolls = drivePolls;`, `        timings.guestLeftAtEpochMs = hopEpochNow();
        if (actorId.startsWith("draw#")) { const sequence = ++driveProfileSequence; if (sequence <= 24 || sequence % 128 === 0 || drivePolls >= 8 || driveProfile.initialPollMs + driveProfile.pollMs + driveProfile.yieldMs >= 50) console.log("DRAW_DRIVE_PROFILE " + JSON.stringify({sequence, actorId, ...driveProfile, drivePolls, driveStopped, endedAtEpochMs: timings.guestLeftAtEpochMs})); }
        timings.drivePolls = drivePolls;`],
 ];
 for (const [before, after] of changes) {
  const at = source.indexOf(before);
  if (at < 0 || source.indexOf(before, at + before.length) !== -1) throw new Error("Worker anchor missing or ambiguous: " + before);
  source = source.slice(0, at) + after + source.slice(at + before.length);
 }
 return source;
}

/** 🚦 Routes only the same-origin materialized worker and retains bounded console samples. */
export async function installDriveProfile(page, origin, report, save) {
 if (process.env.DRAW_FRESH_PROFILE_DRIVE !== "1") return;
 const profile = report.driveProfile = {count:0, samples:[], last:null, routed:0, peaks:[]};
 await page.context().route(address => address.origin === origin && address.pathname.endsWith("shard-worker.js"), async route => {
  const response = await route.fetch();
  if (!response.ok()) throw new Error("Worker fetch failed: " + response.status());
  const headers = response.headers();
  if (!/^(?:text|application)\/(?:javascript|ecmascript)\b/i.test(headers["content-type"] || "")) throw new Error("Unexpected worker content type: " + headers["content-type"]);
  const body = instrumentDrive(await response.text());
  delete headers["content-length"];
  delete headers["content-encoding"];
  await route.fulfill({response, headers, body});
  profile.routed++;
  save();
 });
 let previous;
 const observe = message => {
  const text = message.text();
  if (!text.startsWith("DRAW_DRIVE_PROFILE ") || text === previous) return;
  previous = text;
  try {
   const sample = JSON.parse(text.slice("DRAW_DRIVE_PROFILE ".length));
   profile.count++;
   if (profile.samples.length < 24) profile.samples.push(sample);
   profile.last = sample;
   profile.peaks.push(sample);
   const wall = value => value.initialPollMs + value.pollMs + value.yieldMs;
   profile.peaks.sort((left,right) => wall(right)-wall(left));
   if (profile.peaks.length > 12) profile.peaks.pop();
   save();
  } catch (error) { profile.error = String(error); save(); }
 };
 page.on("console", observe);
 page.on("worker", worker => worker.on("console", observe));
}
