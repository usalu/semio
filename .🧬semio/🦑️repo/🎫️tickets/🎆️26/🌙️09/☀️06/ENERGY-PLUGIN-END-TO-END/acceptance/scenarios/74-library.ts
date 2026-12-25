import {example, shows, until, INSPECTOR, type Context, type Scenario} from "../lib.ts";
import {activate, deselect, families, library, listed, open, pick, redo, reveal, undo, type Family, type Item} from "../model.ts";

const PRESENT = /already in the model|bereits im Modell/u;
type Counts = Record<string, number>;

const tally = async (context: Context, wanted: Family[]): Promise<Counts> => {
  const found: Counts = {};
  for (const family of wanted) found[family.family] = (await listed(context, family)).length;
  return found;
};
const reaches = (context: Context, wanted: Family[], accept: (found: Counts) => boolean) => until(async () => {
  const found = await tally(context, wanted);
  return accept(found) ? found : null;
}, 20_000, 200);
const equals = (expected: Counts) => (found: Counts) => Object.entries(expected).every(([family, count]) => found[family] === count);

const offer = async (context: Context, item: Item, zone: string | null) => {
  if (zone) await pick(context, zone);
  else await deselect(context);
  await open(context, INSPECTOR, "library");
  return reveal(context, `[id$="/${INSPECTOR}.library.${item.item}"]`, INSPECTOR);
};

const insert = async (context: Context, item: Item, zone: string | null) => {
  const id = item.item;
  const wanted = families().filter(family => item.objects.some(object => object.family === family.family));
  const before = await tally(context, wanted);
  const row = await offer(context, item, zone);
  if (!context.check(`${id} offered`, row)) return;
  const text = await row.innerText();
  context.check(`${id} names its source`, text.includes(item.label.en) || text.includes(item.label.de), text.slice(0, 160));
  context.check(`${id} shows provenance`, /Source:|Quelle:/u.test(text + (await row.locator("[title]").evaluateAll((elements: Element[]) => elements.map(element => element.getAttribute("title")).join(" ")))));
  const began = performance.now();
  await row.click();
  const grown = await reaches(context, wanted, found => wanted.some(family => found[family.family]! > before[family.family]!));
  if (!grown) {
    context.check(`${id} inserts or says it is present`, await shows(context, PRESENT, 3000), JSON.stringify(before));
    return;
  }
  context.measure(`insert ${id}`, performance.now() - began);
  const fits = wanted.every(family => grown.value![family.family]! - before[family.family]! <= item.objects.filter(object => object.family === family.family).length);
  context.check(`${id} inserts`, fits, `${JSON.stringify(before)} -> ${JSON.stringify(grown.value)}`);
  await undo(context);
  context.check(`${id} one undo removes it`, await reaches(context, wanted, equals(before)));
  await redo(context);
  context.check(`${id} redo`, await reaches(context, wanted, equals(grown.value!)));
  const again = await offer(context, item, zone);
  if (!again) return;
  await again.click();
  if (item.category === "loads" || item.category === "hvac") {
    await context.page.waitForTimeout(3000);
    const after = await tally(context, wanted);
    context.check(`${id} second insert reuses schedules`, wanted.filter(family => family.group === "schedules").every(family => after[family.family] === grown.value![family.family]), JSON.stringify(after));
  } else {
    context.check(`${id} second insert is refused as present`, await shows(context, PRESENT, 10_000));
    context.check(`${id} second insert adds nothing`, equals(grown.value!)(await tally(context, wanted)));
  }
};

export const scenario: Scenario = {id: "library", title: "Insert every library item", async run(context) {
  if (!context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  const zone = (await listed(context, families().find(family => family.family === "zones")!))[0];
  if (!context.check("a zone to insert into", zone)) return;
  const items = library();
  for (const item of items.filter(item => !item.zone)) await insert(context, item, null);
  for (const item of items.filter(item => item.zone)) await insert(context, item, zone!.key);
  await deselect(context);
  await open(context, INSPECTOR, "library");
  const loads = items.find(item => item.zone)!;
  context.check("zone items are offered only with a zone", !await activate(context, INSPECTOR, `${INSPECTOR}.library.${loads.item}`), loads.item);
  await context.shot("inserted");
}};
