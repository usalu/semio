/** 🏠️ Rooms, quantities, energy figures, schedules, element counts and glTF nodes of four models, read from one build's own exports, then compared with another build's.
 * usage: BASE=url bun rooms-compare-1229.mjs [demo,house,office,x3]   (writes acc1229/rooms/<port>/)
 *        bun rooms-compare-1229.mjs --diff 6349 6350                   (writes acc1229/rooms/diff-6349-6350.json) */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { launch, visit, out, save, copiesFile, TAG } from "./lib-1229.mjs";

const FORMATS = [["json", "json"], ["csv", "csv"], ["ifc4", "ifc"], ["gbxml", "gbxml"], ["energy", "energy"], ["glb", "glb"]];

const MODELS = ["demo", "house", "office", "x3"];
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");

/** 🧾️ Reads a complete paired set of exports through the checksums recorded when each download finished. */
export function readVerifiedRoomExportsV1(name, report, read) {
  if (report?.name !== name) throw Error(`Missing room export report for ${name}`);
  if (report.stopped || report.pageErrors?.length) throw Error(`${name}: ${report.stopped ?? report.pageErrors[0]}`);
  const result = new Map();
  for (const [format, extension] of FORMATS) {
    const row = report.files?.[format], path = `model.${extension}`;
    if (!row || row.failed || !Number.isSafeInteger(row.bytes) || row.bytes <= 0 || !/^[a-f0-9]{64}$/u.test(row.sha256)) {
      throw Error(`${name}: ${path}: ${row?.failed ?? "missing export evidence"}`);
    }
    const bytes = read(path);
    if (!Buffer.isBuffer(bytes) || bytes.length !== row.bytes || sha256(bytes) !== row.sha256) throw Error(`${name}: ${path} changed after export`);
    result.set(path, bytes);
  }
  return result;
}

async function collect(names) {
  if (!names.length || new Set(names).size !== names.length || names.some(name => !MODELS.includes(name))) throw Error("Provide distinct model names: " + MODELS.join(", "));
  const browser = await launch();
  let failed = false;
  try {
    for (const name of names) {
      const folder = out("rooms", TAG, name), log = { name, files: {}, errors: [], pageErrors: [] };
      save(folder, "log.json", log);
      let run;
      try {
        if (name === "x3") {
          const made = await copiesFile(browser, folder, 3, 20);
          run = await visit(browser, folder);
          await run.importFile(made.file);
          log.wallsAfter = await run.untilWalls(made.walls);
          await run.page.waitForTimeout(30000);
        } else {
          run = await visit(browser, folder, { example: name });
          await run.page.waitForTimeout(8000);
        }
        await run.shot("loaded");
        for (const [format, extension] of FORMATS) {
          const started = Date.now();
          try {
            const bytes = await run.download(`model.${extension}`, format, "plan", /gbxml|energy/.test(format) ? 150000 : 60000);
            if (!bytes.length) throw Error("empty export");
            log.files[format] = { bytes: bytes.length, sha256: sha256(bytes), seconds: (Date.now() - started) / 1000 };
          } catch (error) {
            log.files[format] = { failed: error.message.split("\n")[0] };
            await run.shot(`failed-${format}`);
            log.files[format].said = await run.page.locator('[role="alert"], [data-slot="window-tool-result"]').allInnerTexts().catch(() => []);
            await run.page.keyboard.press("Escape");
            await run.page.keyboard.press("Escape");
          }
          console.log(TAG, name, format, JSON.stringify(log.files[format]));
          save(folder, "log.json", log);
        }
      } catch (error) {
        log.stopped = error.message.split("\n")[0];
        console.log(TAG, name, "stopped", log.stopped);
      } finally {
        if (run) {
          log.pageErrors = run.errors.slice(0, 30);
          log.errors = [...run.errors, ...run.console].slice(0, 30);
          await run.close().catch(error => { log.stopped ??= error.message.split("\n")[0]; });
        }
        failed ||= Boolean(log.stopped || log.pageErrors.length || FORMATS.some(([format]) => !log.files[format]?.sha256));
        save(folder, "log.json", log);
      }
    }
  } finally { await browser.close(); }
  return failed;
}

const NUMBER = /-?\d+(?:\.\d+)?(?:[eE]-?\d+)?/g;
/** 📏️ Lines of two texts, equal when their words agree and every number agrees within `tolerance`. */
export function lineDiff(left, right, tolerance = 1e-4) {
  const key = (line) => line.replace(NUMBER, "#");
  const bag = new Map();
  for (const line of right) { const k = key(line); if (!bag.has(k)) bag.set(k, []); bag.get(k).push(line); }
  const onlyLeft = [], close = (a, b) => { const x = a.match(NUMBER) ?? [], y = b.match(NUMBER) ?? []; return x.length === y.length && x.every((v, i) => Math.abs(Number(v) - Number(y[i])) <= tolerance); };
  const changed = [];
  for (const line of left) {
    const list = bag.get(key(line));
    if (!list?.length) { onlyLeft.push(line); continue; }
    let at = list.findIndex((other) => close(line, other));
    if (at < 0) { changed.push([line, list[0]]); at = 0; }
    list.splice(at, 1);
  }
  return { changed, onlyLeft, onlyRight: [...bag.values()].flat() };
}

/** 🏗️ A Part 21 file as rows by id. */
function step(text) {
  const rows = new Map();
  for (const found of text.matchAll(/^#(\d+)\s*=\s*([A-Z0-9_]+)\((.*)\);\s*$/gm)) {
    const args = []; let depth = 0, quoted = false, start = 0; const body = found[3];
    for (let i = 0; i <= body.length; i += 1) {
      const c = body[i];
      if (quoted) { if (c === "'") quoted = false; continue; }
      if (c === "'") quoted = true; else if (c === "(") depth += 1; else if (c === ")") depth -= 1; else if ((c === "," && depth === 0) || i === body.length) { args.push(body.slice(start, i).trim()); start = i + 1; }
    }
    rows.set(found[1], { type: found[2], args });
  }
  return rows;
}
const text = (value) => (value?.startsWith("'") ? value.slice(1, -1) : "");
const refs = (value) => [...(value ?? "").matchAll(/#(\d+)/g)].map((m) => m[1]);

/** 🧮️ Every element with its class, name, storey, quantities and property values; rooms are the spaces. */
export function ifcElements(source) {
  const rows = step(source), elements = new Map();
  const storey = new Map();
  for (const row of rows.values()) if (row.type === "IFCRELAGGREGATES" || row.type === "IFCRELCONTAINEDINSPATIALSTRUCTURE") {
    const [whole, parts] = row.type === "IFCRELAGGREGATES" ? [row.args[4], row.args[5]] : [row.args[5], row.args[4]];
    const holder = rows.get(refs(whole)[0]);
    for (const part of refs(parts)) storey.set(part, text(holder?.args[2]));
  }
  const element = (id) => {
    const row = rows.get(id), guid = text(row.args[0]);
    if (!elements.has(guid)) elements.set(guid, { guid, type: row.type, name: text(row.args[2]), longName: row.type === "IFCSPACE" ? text(row.args[7]) : undefined, storey: storey.get(id) ?? "", values: {} });
    return elements.get(guid);
  };
  for (const [id, row] of rows) if (row.type === "IFCSPACE") element(id);
  for (const row of rows.values()) {
    if (row.type !== "IFCRELDEFINESBYPROPERTIES") continue;
    const set = rows.get(refs(row.args[5])[0]); if (!set) continue;
    const members = set.type === "IFCELEMENTQUANTITY" ? refs(set.args[5]) : set.type === "IFCPROPERTYSET" ? refs(set.args[4]) : [];
    for (const object of refs(row.args[4])) {
      const found = element(object);
      for (const member of members) {
        const value = rows.get(member); if (!value) continue;
        found.values[`${text(set.args[2])}.${text(value.args[0])}`] = set.type === "IFCELEMENTQUANTITY" ? value.args[3] : value.args[2];
      }
    }
  }
  return elements;
}

/** 🧊️ The glTF nodes with id, name and the bounds of their mesh. */
function nodes(glb) {
  const scene = JSON.parse(glb.subarray(20, 20 + glb.readUInt32LE(12)).toString());
  return scene.nodes.map((node) => {
    const bounds = (scene.meshes?.[node.mesh]?.primitives ?? []).map((p) => scene.accessors[p.attributes.POSITION]).map((a) => `${a.min.map((v) => v.toFixed(3))}|${a.max.map((v) => v.toFixed(3))}`).sort();
    return `${node.extras?.id ?? ""} ${node.extras?.kind ?? ""} ${node.name ?? ""} ${bounds.join(" ")}`;
  }).sort();
}

function diff(a, b) {
  if (!/^[a-z0-9][a-z0-9-]{0,40}$/u.test(a ?? "") || !/^[a-z0-9][a-z0-9-]{0,40}$/u.test(b ?? "") || a === b) throw Error("Provide two distinct export run tags");
  const result = {};
  for (const name of MODELS) {
    const found = result[name] = {};
    let pair;
    try {
      pair = [a, b].map(tag => {
        const folder = out("rooms", tag, name);
        const read = path => readFileSync(join(folder, path));
        return readVerifiedRoomExportsV1(name, JSON.parse(read("log.json").toString("utf8")), read);
      });
    } catch (error) {
      found.failed = String(error.message).split("\n")[0];
      continue;
    }
    const both = path => pair.map(bundle => bundle.get(path));
    const text = path => both(path).map(bytes => bytes.toString("utf8"));
    const [left, right] = text("model.json").map(value => JSON.parse(value));
    const counts = model => Object.fromEntries(Object.entries(model).filter(([, value]) => value && typeof value === "object" && !Array.isArray(value)).map(([key, value]) => [key, Object.keys(value).length]));
    const [cx, cy] = [counts(left), counts(right)];
    found.counts = Object.fromEntries([...new Set([...Object.keys(cx), ...Object.keys(cy)])].filter(key => cx[key] !== cy[key]).map(key => [key, [cx[key], cy[key]]]));
    found.walls = [cx.walls, cy.walls];
    found.rooms = [cx.rooms, cy.rooms];
    found.modelJson = lineDiff(JSON.stringify(left, null, 1).split("\n"), JSON.stringify(right, null, 1).split("\n"));

    const [x, y] = text("model.ifc").map(ifcElements);
    const spaces = map => [...map.values()].filter(e => e.type === "IFCSPACE");
    const describe = e => `${e.type} ${e.name} ${e.longName ?? ""} ${e.storey}`;
    found.spaces = [spaces(x).length, spaces(y).length];
    found.elements = [x.size, y.size];
    found.missing = [...x.values()].filter(e => !y.has(e.guid)).map(describe);
    found.extra = [...y.values()].filter(e => !x.has(e.guid)).map(describe);
    found.values = [];
    for (const [guid, e] of x) {
      const f = y.get(guid);
      if (!f) continue;
      for (const key of ["type", "name", "longName", "storey"]) if (e[key] !== f[key]) found.values.push(`${e.type} ${e.name} ${key}: ${e[key]} -> ${f[key]}`);
      for (const key of new Set([...Object.keys(e.values), ...Object.keys(f.values)])) {
        const [p, q] = [e.values[key], f.values[key]];
        const n = value => Number(String(value).replace(/^[A-Z]+\((.*)\)$/u, "$1"));
        if (p !== q && !(Number.isFinite(n(p)) && Number.isFinite(n(q)) && Math.abs(n(p) - n(q)) <= 1e-4)) found.values.push(`${e.type} ${e.name} ${e.longName ?? ""} [${e.storey}] ${key}: ${p} -> ${q}`);
      }
    }
    save(out("rooms"), `spaces-${name}.json`, { [a]: spaces(x), [b]: spaces(y) });
    for (const file of ["model.csv", "model.gbxml", "model.energy"]) found[file] = lineDiff(...text(file).map(value => value.split(/\r?\n/u)));
    const [glbLeft, glbRight] = both("model.glb").map(nodes);
    found.gltf = { count: [glbLeft.length, glbRight.length], ...lineDiff(glbLeft, glbRight, 1e-3) };
  }
  save(out("rooms"), `diff-${a}-${b}.json`, result);
  const short = (v) => v?.changed ? `changed ${v.changed.length}, only ${a} ${v.onlyLeft.length}, only ${b} ${v.onlyRight.length}` : v;
  for (const [name, found] of Object.entries(result)) console.log(name, JSON.stringify({ failed: found.failed, rooms: found.rooms, spaces: found.spaces, counts: found.counts, missing: found.missing?.length, extra: found.extra?.length, values: found.values?.length, modelJson: short(found.modelJson), csv: short(found["model.csv"]), gbxml: short(found["model.gbxml"]), energy: short(found["model.energy"]), gltf: short(found.gltf) }));
  return Object.values(result).some(found => found.failed);
}

if (import.meta.main) {
  const failed = process.argv[2] === "--diff" ? diff(process.argv[3], process.argv[4]) : await collect((process.argv[2] ?? MODELS.join(",")).split(","));
  process.exitCode = failed ? 1 : 0;
}
