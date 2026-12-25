/** 🗺️ Wave A row 8: the plan view and the way back to 3d, by palette and by key, without an undo step. */
import {shows, until, MOD, type Context, type Scenario} from "../lib.ts";
import {command, german, load, undo} from "./90-weather.ts";

const PLAN = {en: /^view plan\b/iu, de: /^draufsicht\b/iu};
const THREE = {en: /^view 3d\b/iu, de: /^3d-ansicht\b/iu};
const SURFACE = '[data-surface-id*="energy.model.3d"]';

type Pose = {position: number[]; target: number[]; up: number[]; zoom: number; projection: string};

/** 🎥️ The camera the 3d window is looking through right now. */
const pose = (context: Context): Promise<Pose | null> => context.page.evaluate((selector: string) => JSON.parse(document.querySelector(selector)?.getAttribute("data-viewport-camera-json") ?? "null"), SURFACE);
const apart = (a: number[], b: number[]): number => Math.hypot(...a.map((value, axis) => value - b[axis]!));
/** 🗺️ Parallel projection straight down, north up: vertical and parallel walls cannot converge. */
const plan = ({position, target, up, projection}: Pose): boolean => projection === "orthographic" && apart(position.slice(0, 2), target.slice(0, 2)) < 1e-3 && position[2]! > target[2]! && up[1]! > 0.999;
const perspective = ({position, target, projection}: Pose): boolean => projection !== "orthographic" && apart(position.slice(0, 2), target.slice(0, 2)) > 0.5 * (position[2]! - target[2]!);
const reaches = async (context: Context, wanted: (view: Pose) => boolean): Promise<Pose | null> => (await until(async () => {const view = await pose(context); return view && wanted(view) ? view : null;}, 10_000, 200))?.value ?? null;
/** 📐️ The camera once the host's framing stopped changing it. */
const settled = async (context: Context, wanted: (view: Pose) => boolean): Promise<Pose | null> => {
  if (!await reaches(context, wanted)) return null;
  await context.page.waitForTimeout(1500);
  const view = await pose(context);
  return view && wanted(view) ? view : null;
};
const same = (a: Pose, b: Pose): boolean => apart(a.target, b.target) < 0.05 && Math.abs(a.zoom - b.zoom) < 0.02 * b.zoom;
const offered = async (context: Context, label: RegExp): Promise<boolean> => {
  await context.page.keyboard.press(MOD + "+p");
  await context.page.getByRole("option").first().waitFor({timeout: 5000}).catch(() => {});
  const found = (await context.page.getByRole("option").allInnerTexts()).some((entry: string) => label.test(entry.split("\n")[0]!.trim()));
  await context.page.keyboard.press("Escape");
  return found;
};
/** 🖱️ Drags across a corner of the 3d window with one mouse button. */
const drag = async (context: Context, button: "left" | "right"): Promise<void> => {
  const box = await context.page.locator(SURFACE).first().boundingBox();
  await context.page.mouse.move(box.x + box.width * 0.1, box.y + box.height * 0.2);
  await context.page.mouse.down({button});
  await context.page.mouse.move(box.x + box.width * 0.4, box.y + box.height * 0.7, {steps: 12});
  await context.page.mouse.up({button});
  await context.page.keyboard.press("Escape");
  await context.page.waitForTimeout(1500);
};

export const scenario: Scenario = {id: "view", title: "Plan view and back to 3d", async run(context) {
  if (!await load(context)) return;
  if (!context.check("3d window starts in perspective", await reaches(context, perspective))) return;
  await drag(context, "left");
  const left = await settled(context, perspective);
  const found = await command(context, PLAN.en);
  if (!context.pending("plan view command in the palette", found, found ?? "no palette entry")) return;
  const first = await settled(context, plan);
  context.pending("plan view is orthographic, straight down, north up", first);
  await context.shot("plan");
  await undo(context);
  await context.page.waitForTimeout(1000);
  context.pending("the view is not an undo step", await reaches(context, plan));
  context.pending("3d view command returns", await command(context, THREE.en));
  const back = await settled(context, perspective);
  context.pending("3d view restores the pose that was left", back && left && apart(back.position, left.position) < 0.05 && apart(back.target, left.target) < 0.05);
  await context.shot("3d");
  await context.page.keyboard.press("Shift+P");
  context.pending("shift+p shows the plan", await settled(context, plan));
  await context.page.keyboard.press("w");
  context.pending("draw window in the plan says to switch to 3d", await shows(context, /edge-on[^\n]*Shift\+O/u));
  context.pending("that hint in German", await german(context, () => shows(context, /hochkant[^\n]*Umschalt\+O/u)));
  await context.page.keyboard.press("v");
  await drag(context, "right");
  await context.page.mouse.wheel(0, -400);
  await context.page.waitForTimeout(1500);
  const moved = await pose(context);
  context.pending("the plan can be panned and zoomed away", moved && first && !same(moved, first));
  await context.page.keyboard.press("Shift+P");
  const again = await settled(context, plan);
  context.pending("shift+p returns to the fitted plan after moving", again && first && same(again, first));
  await context.page.keyboard.press("Shift+O");
  context.pending("shift+o returns to 3d", await reaches(context, perspective));
  context.pending("view commands in German", await german(context, async () => await offered(context, PLAN.de) && await offered(context, THREE.de)));
}};
