/** 👥️ Two people on one drawing through a served hub: presence, an edit, a delete under the other's running drag, and undo of one's
 * own work only. Run with bun: `--hub <url> --serve-a <url> --serve-b <url> --humans <json of two {label,email,password}> --locale
 * en|de --output <dir>`. The humans are the hub's seeded test accounts. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium } from "playwright";
import { boot, type Human, openSessions, readStatus, type Session, signIn, until } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🔑️sessions/🟦️.ts";
import { awaitMounted, awaitSharedSpace, creatableKinds, createArtifact, openSpace, settleHome } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🏠️space-creation-and-edits/🟦️.ts";
import { seedSharedSpaceThroughHub } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🟦️.ts";

const args = process.argv.slice(2);
const flag = (name: string): string => { const index = args.indexOf(name); assert(index >= 0 && args[index + 1] && !args[index + 1]!.startsWith("--"), `${name} required`); return args[index + 1]!; };
const humans = JSON.parse(readFileSync(resolve(flag("--humans")), "utf8")) as readonly Human[];
assert.equal(humans.length, 2, "Two humans required");
const locale = flag("--locale"), output = resolve(flag("--output")), mod = process.platform === "darwin" ? "Meta" : "Control";
const budget = 180_000;
const checks: Record<string, boolean> = {};
const check = (name: string, pass: boolean): void => { checks[name] = pass; console.log(`[draw-two-users] ${pass ? "PASS" : "FAIL"} ${name}`); };

const surface = (session: Session) => session.page.locator("[data-drawing-surface]").first();
const layers = (session: Session) => session.page.locator('[data-canvas-outline] [role="option"]');
const holds = async (name: string, count: number): Promise<void> => {
  const seen = await until(async () => ((await layers(A).count()) === count && (await layers(B).count()) === count ? true : null), 45_000);
  check(name, seen !== null);
};
const key = async (session: Session, value: string): Promise<void> => { await surface(session).focus(); await session.page.keyboard.press(value); };
const centre = async (session: Session): Promise<[number, number]> => { const box = await surface(session).boundingBox(); assert(box); return [box.x + box.width / 2, box.y + box.height / 2]; };

mkdirSync(output, { recursive: true });
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const [A, B] = (await openSessions(browser, [flag("--serve-a"), flag("--serve-b")], humans, locale)) as [Session, Session];
try {
  for (const session of [A, B]) { await boot(session); await signIn(session); await settleHome(session); }
  const spaceId = await seedSharedSpaceThroughHub(flag("--hub"), A.human, B.human.email, "editor" as Parameters<typeof seedSharedSpaceThroughHub>[3], `Draw two users ${Date.now() % 100000}`);
  await awaitSharedSpace(A, spaceId, []);
  await awaitSharedSpace(B, spaceId, []);
  await openSpace(A, spaceId, []);
  const kind = (await creatableKinds(A)).find((entry) => entry.kindId === "2d.drawing");
  assert(kind, "The space offers no drawing");
  await createArtifact(A, `Two users ${Date.now() % 100000}`, kind, budget);
  await awaitMounted(A, budget);
  await openSpace(B, spaceId, []);
  await B.page.goto(new URL(new URL(A.page.url()).pathname, B.url).href, { waitUntil: "domcontentloaded" });
  await awaitMounted(B, budget);
  check("presence shows two people on both sides", (await until(async () => ((await readStatus(A.page)).peers.length === 2 && (await readStatus(B.page)).peers.length === 2 ? true : null), 45_000)) !== null);

  await key(A, "r");
  await key(A, "Enter");
  await holds("an edit reaches the other person", 1);

  await key(A, "v");
  await A.page.mouse.move(...(await centre(A)));
  await A.page.mouse.down();
  const [x, y] = await centre(A);
  await A.page.mouse.move(x + 40, y + 30, { steps: 8 });
  await key(B, "v");
  await key(B, `${mod}+a`);
  await key(B, "Delete");
  await A.page.mouse.move(x + 80, y + 60, { steps: 8 });
  await A.page.mouse.up();
  await holds("a delete under a running drag removes the layer for both", 0);
  check("the drag under a delete raised no page error", !A.lines.some((line) => / pageerror /u.test(line)));

  await key(B, `${mod}+z`);
  await holds("undo restores the deleted layer for both", 1);
  await key(A, "o");
  await key(A, "Enter");
  await holds("a second edit reaches both", 2);
  await key(B, "r");
  await key(B, "Enter");
  await holds("the other person's edit reaches both", 3);
  await key(A, `${mod}+z`);
  await holds("undo takes back one's own edit only", 2);
} finally {
  writeFileSync(join(output, "two-users-report.json"), JSON.stringify({ locale, checks, faults: { a: A.lines.filter((line) => / (error|pageerror) /u.test(line)).slice(-40), b: B.lines.filter((line) => / (error|pageerror) /u.test(line)).slice(-40) } }, null, 2));
  await A.page.screenshot({ path: join(output, "a.png") }).catch(() => undefined);
  await B.page.screenshot({ path: join(output, "b.png") }).catch(() => undefined);
  await browser.close().catch(() => undefined);
  if (!Object.values(checks).every(Boolean) || Object.keys(checks).length < 7) process.exitCode = 1;
}
