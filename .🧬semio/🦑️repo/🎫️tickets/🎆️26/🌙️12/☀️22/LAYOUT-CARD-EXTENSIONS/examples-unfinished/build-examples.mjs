// 📚️ Writes the brochure, poster and performance example documents from the drafts beside this script and estimates that every text fits.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const opentype = (await import(join(root, "node_modules/opentype.js/dist/opentype.module.js")));
const assets = join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets");
const font = (path) => { const bytes = readFileSync(join(root, path)); return opentype.parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength)); };
const fonts = { "Layout Sans": font("🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf"), Anta: font("🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font/🅰️anta/🅰️Anta-Regular.ttf") };
const draft = (name) => readFileSync(join(here, `${name}.dsl`), "utf8");
const PAGE = "\uE000", PAGES = "\uE001";
const quote = (value) => JSON.stringify(value);
const bytes = (value) => Buffer.byteLength(value, "utf8");

const story = (id, style, markup) => {
  let content = "";
  const runs = [];
  for (const piece of markup.split(/(\*\*[^*]+\*\*|__[^_]+__|~~[^~]+~~)/).filter(Boolean)) {
    const character = piece.startsWith("**") ? "accent" : piece.startsWith("__") ? "emphasis" : piece.startsWith("~~") ? "quiet" : "_";
    const text = character === "_" ? piece : piece.slice(2, -2);
    runs.push(`${bytes(content)} ${bytes(content + text)} ${style} ${character}`);
    content += text;
  }
  return ` { id=${id} content=${quote(content)}\n style-runs [start:UINT end:UINT paragraph-style-id:REF character-style-id:REF] {\n${runs.join("\n")}\n} }`;
};

const box = (name, x, y, width, height) => ` ${name} {\n x=${x} y=${y} width=${width} height=${height}${name === "bounds" ? " rotation=0" : ""}\n }`;
const frame = (head, [x, y, w, h]) => ` ${head}\n${box("bounds", x, y, w, h)}`;
const text = (layer) => (id, storyId, at, next) => `${frame(`text id=${id} layer-id=${layer} story-id=${storyId}${next ? ` thread-next=${next}` : ""} columns=1 wrap-mode=box`, at)}\n${box("inset", 0, 0, at[2], at[3])}`;
const card = (layer) => (id, kind, content, at, link) => frame(`card id=${id} layer-id=${layer} card-kind=${kind} content=${quote(JSON.stringify(content))}${link ? ` link-id=${link}` : ""}`, at);
const rect = (layer) => (id, fill, at) => frame(`rect id=${id} layer-id=${layer} fill=${fill}`, at);
const image = (layer) => (id, link, at) => frame(`image id=${id} layer-id=${layer} link-id=${link}`, at);
const idOf = (block) => block.match(/ id=(\S+)/)[1];
const layers = (rows) => ` layers [id:TEXT name:TEXT visible:BOOL locked:BOOL object-ids:LIST] {\n${rows.map(([id, name, frames, locked]) => `${id} ${quote(name)} true ${!!locked} [ ${frames.map(idOf).join(" ")} ]`).join("\n")}\n}`;
const groups = (rows) => ` groups [id:TEXT name:TEXT parent-id:TEXT frame-ids:LIST] {\n${[...rows].sort().map(([id, name, ids]) => `${id} ${quote(name)} _ [ ${[...ids].sort().join(" ")} ]`).join("\n")}\n }`;
const page = ({ id, name, spread, parent, columns = 2, rows, grouped = [], guides = ["48 420 499 0", "297.5 48 0 738"], overrides = "" }) => ` { id=${id} name=${quote(name)} spread-id=${spread}${parent ? ` parent-page-id=${parent}` : ""} width=595 height=842
 margins {
 top=48 right=48 bottom=56 left=48
 }
 columns {
 count=${columns} gutter=19
 }
 layer-ids=[ ${rows.map(([id]) => id).join(" ")} ]
 frames {
${rows.flatMap(([, , frames]) => frames).join("\n")}
}
 guides [x:NUM y:NUM width:NUM height:NUM] {
${guides.join("\n")}
 }
${layers(rows)}
 overrides [object-id:REF bounds:BLOCK visible:BOOL locked:BOOL] {
${overrides}
 }
${groups(grouped)} }`;

const paragraph = (id, name, family, size, leading, extra = "") => ` { id=${id} name=${quote(name)} font-family=${quote(family)} font-size=${size} font-weight=400 leading=${leading} tracking=0 alignment=${id.endsWith("right") ? "right" : "left"}${extra} }`;

function brochure() {
  const source = draft("brochure");
  const links = source.slice(source.indexOf("] links=["), source.indexOf("] parent-pages=["));
  const characters = source.slice(source.indexOf("] character-styles=["), source.indexOf("] stories=["));
  const paragraphs = [
    paragraph("display", "Display / Titel", "Anta", 34, 39.1),
    paragraph("heading", "Heading / Überschrift", "Anta", 18, 22.5),
    paragraph("body", "Body / Fliesstext", "Layout Sans", 10, 14, " space-after=7"),
    paragraph("bullet", "Bulleted list / Aufzählung", "Layout Sans", 10, 14, ' space-after=4 first-line-indent=-10 left-indent=10 list-kind=bullet list-marker="•"'),
    paragraph("caption", "Caption / Bildlegende", "Layout Sans", 8, 11),
    paragraph("caption-right", "Caption right / Bildlegende rechts", "Layout Sans", 8, 11),
  ];
  const stories = [
    story("footer-left", "caption", `**${PAGE}    Studio Lindenhof**~~  ·  Garden pavilion / Gartenpavillon~~`),
    story("footer-right", "caption-right", `~~Open days / Tage der offenen Tür  ·  ~~**May – Mai    ${PAGE}**`),
    story("cover-title-en", "display", "The Lindenhof Pavilion"),
    story("cover-title-de", "heading", "**Der Lindenhof-Pavillon**"),
    story("cover-lead", "body", "__A timber room in the garden.__ Ein Raum aus Holz im Garten."),
    story("idea-heading-en", "heading", "A room without walls"),
    story("idea-heading-de", "heading", "Ein Zimmer ohne Wände"),
    story("idea-en", "body", "The pavilion gives the garden **a room without walls**. Six larch posts carry a pitched roof, and the floor floats a hand above the lawn, so rain runs off underneath and the grass keeps growing.\nIn summer it is a table for twelve. In autumn it takes the apple harvest, and in winter it is a dry place for wood and tools. Nothing has to be cleared away between one season and the next, because the room was never meant for one use only.\nEverything is **screwed, not glued**. __Each part can be replaced or reused__: a board that weathers badly is taken off in minutes, and the frame can move with you if the garden ever changes hands.\nThe roof keeps the noon sun off the table and lets the low evening light in from the west. We drew it for this one garden, to the centimetre, and built it from timber that grew less than an hour away.\nBefore we draw anything we sit in your garden for an afternoon. Where does the shade fall at five o'clock? Which way do the children run? The answers decide where the posts stand, how high the eaves sit and which side stays open to the view."),
    story("idea-de", "body", "Der Pavillon gibt dem Garten **ein Zimmer ohne Wände**. Sechs Lärchenpfosten tragen ein Satteldach, der Boden schwebt eine Hand breit über der Wiese: Regen läuft darunter ab, und das Gras wächst weiter.\nIm Sommer ist er eine Tafel für zwölf. Im Herbst nimmt er die Apfelernte auf, im Winter ist er ein trockener Platz für Holz und Geräte. Zwischen den Jahreszeiten muss nichts weggeräumt werden, denn der Raum war nie nur für eines gedacht.\nAlles ist **geschraubt statt geleimt**. __Jedes Teil lässt sich ersetzen__ oder wiederverwenden: Ein verwittertes Brett ist in Minuten gelöst, und das Gerüst kann mit umziehen.\nDas Dach hält die Mittagssonne vom Tisch fern und lässt das flache Abendlicht von Westen herein. Wir haben es für genau diesen Garten gezeichnet und aus Holz gebaut, das keine Stunde entfernt gewachsen ist.\nBevor wir zeichnen, sitzen wir einen Nachmittag in Ihrem Garten. Wohin fällt um fünf Uhr der Schatten? Welchen Weg rennen die Kinder? Die Antworten bestimmen, wo die Pfosten stehen, wie hoch die Traufe liegt und welche Seite zur Aussicht offen bleibt."),
    story("idea-caption-en", "caption", "**Figure 1.** Board cladding in untreated larch."),
    story("idea-caption-de", "caption", "**Abbildung 1.** Schalung aus unbehandelter Lärche."),
    story("place-heading", "heading", "Place and material / Ort und Material"),
    story("materials-heading-en", "heading", "Materials"),
    story("materials-heading-de", "heading", "Material"),
    story("materials-en", "bullet", "**Posts:** larch from local forests\n**Roof:** larch shingles, three layers\n**Floor:** oak boards on screw piles\n**Fittings:** stainless steel, all screwed\n**Finish:** __none__, the wood turns silver"),
    story("materials-de", "bullet", "**Pfosten:** Lärche aus der Region\n**Dach:** Lärchenschindeln, dreilagig\n**Boden:** Eichendielen auf Schraubfundamenten\n**Beschläge:** Edelstahl, alles geschraubt\n**Oberfläche:** __keine__, das Holz wird silbern"),
    story("section-measure", "caption", "~~Width / Breite: 8.00 m~~"),
    story("plan-caption", "caption", "**Figure 2.** Site plan / Lageplan 1:200"),
    story("continued", "heading", "Continued / Fortsetzung"),
    story("next-heading-en", "heading", "From sketch to summer"),
    story("next-heading-de", "heading", "Von der Skizze zum Sommer"),
    story("next-en", "body", "We start on site with a tape and a sketch. Two weeks later you see the model and **a fixed price**. The timber is cut in our workshop in February; in April the frame stands within one day. Planting around the floor follows in May, and in June the first long table is laid. We return after one winter to tighten every screw."),
    story("next-de", "body", "Wir beginnen vor Ort mit Massband und Skizze. Zwei Wochen später sehen Sie das Modell und **einen festen Preis**. Das Holz wird im Februar in unserer Werkstatt zugeschnitten; im April steht das Gerüst an einem Tag. Die Pflanzung folgt im Mai, im Juni wird die erste Tafel gedeckt. Nach einem Winter ziehen wir alle Schrauben nach."),
  ];
  const parentStart = source.indexOf("] parent-pages=[");
  const spreadStart = source.indexOf("] spreads=[");
  const parents = source.slice(parentStart, spreadStart);
  const spreads = source.slice(spreadStart, source.indexOf("] pages=["));

  const cb = "layer-cover-background", cc = "layer-cover-content", cm = "layer-cover-marks";
  const cover = page({ id: "cover", name: "Cover / Titel", spread: "spread-cover", guides: ["48 420 499 0", "297.5 48 0 738"], rows: [
    [cb, "Background / Hintergrund", [rect(cb)("cover-paper", "0.9608,0.9412,0.902,1", [0, 0, 595, 842])], true],
    [cc, "Content / Inhalt", [image(cc)("cover-facade", "facade", [48, 260, 499, 332.6667]), text(cc)("cover-headline", "cover-title-en", [48, 96, 420, 84]), text(cc)("cover-headline-de", "cover-title-de", [48, 184, 420, 28]), text(cc)("cover-leadline", "cover-lead", [48, 624, 360, 36])]],
    [cm, "Marks / Zeichen", [card(cm)("cover-logo", "vector", { fit: "contain" }, [483, 48, 64, 64], "logo"), card(cm)("cover-badge", "shape", { corners: 12, fill: "#f0b056ff", inset: 0.8, regular: true, shape: "star", stroke: "#6e4c34ff", strokeWidth: 1.5 }, [431, 568, 104, 104]), card(cm)("cover-badge-text", "text", { align: "center", color: "#2b1d12ff", fontSize: 11, markdown: "**New**\nNeu", padding: 0, verticalAlign: "middle" }, [447, 600, 72, 40])]],
  ], grouped: [["group-badge", "New badge / Neu-Zeichen", ["cover-badge", "cover-badge-text"]]] });

  const idea = (language, spread, parent, mirrored, words) => {
    const layer = `layer-idea-${words}-content`, id = (name) => `idea-${words}-${name}`;
    const t = text(layer), c = card(layer);
    return page({ id: `idea-${words}`, name: `Idea / Idee (${language.toUpperCase()})`, spread, parent, rows: [[layer, "Content / Inhalt", [
      t(id("heading"), `idea-heading-${language}`, [48, 62, 499, 28]),
      t(id("column-1"), `idea-${language}`, [48, 104, 240, 266], id("column-2")),
      t(id("column-2"), `idea-${language}`, [307, 104, 240, 266]),
      c(id("inset"), "image", { fit: "cover", radius: 6, ...(mirrored ? { flipHorizontal: true, grayscale: true } : {}) }, [mirrored ? 227 : 188, 174, 180, 120], "timber"),
      c(id("picture"), "image", { fit: "cover", radius: 8 }, [48, 392, 499, 258], "facade"),
      t(id("caption"), `idea-caption-${language}`, [48, 660, 499, 14]),
      c(id("panel"), "shape", { fill: "#efe4d0ff", radius: 12, shape: "rectangle", stroke: "#b27e50ff", strokeWidth: 1 }, [48, 700, 499, 70]),
      c(id("quote"), "text", { color: "#6e4c34ff", fontSize: 15, markdown: language === "en" ? "> *Build less, use it longer.*" : "> *Weniger bauen, länger nutzen.*", padding: 4, verticalAlign: "middle" }, [60, 708, 475, 54]),
    ]]], grouped: [[`group-quote-${language}`, language === "en" ? "Quote" : "Zitat", [id("panel"), id("quote")]]] });
  };

  const pc = "layer-place-content";
  const place = page({ id: "place", name: "Place / Ort", spread: "spread-place", parent: "parent-left", rows: [[pc, "Content / Inhalt", [
    text(pc)("place-title", "place-heading", [48, 62, 499, 28]),
    card(pc)("place-model", "model", { background: "#eef3f6ff", color: "#d9b48cff", lineColor: "#3b2a1cff", pitch: 20, projection: "perspective", yaw: 35 }, [48, 104, 499, 326], "pavilion"),
    text(pc)("place-materials-heading-en", "materials-heading-en", [48, 452, 240, 26]),
    text(pc)("place-materials-en", "materials-en", [48, 486, 240, 160]),
    text(pc)("place-materials-heading-de", "materials-heading-de", [307, 452, 240, 26]),
    text(pc)("place-materials-de", "materials-de", [307, 486, 240, 160]),
    image(pc)("place-grain", "timber", [48, 668, 180, 120]),
  ]]] });

  const sc = "layer-section-content";
  const t = text(sc);
  const section = page({ id: "section", name: "Section / Schnitt", spread: "spread-place", parent: "parent-right", rows: [[sc, "Content / Inhalt", [
    card(sc)("section-drawing", "vector", { background: "#f5f0e6ff", fit: "contain" }, [48, 62, 499, 300], "section"),
    card(sc)("section-arrow", "shape", { endArrow: "bar", shape: "line", startArrow: "bar", stroke: "#1e293bff", strokeWidth: 1 }, [48, 370, 499, 16]),
    t("section-measure-label", "section-measure", [48, 390, 240, 14]),
    image(sc)("section-plan", "plan", [48, 420, 240, 160]),
    t("section-plan-caption", "plan-caption", [48, 588, 240, 14]),
    t("section-next-heading-en", "next-heading-en", [307, 420, 240, 26]),
    t("section-next-en", "next-en", [307, 454, 240, 98], "back-next-en"),
    t("section-next-heading-de", "next-heading-de", [48, 622, 499, 26]),
    t("section-next-de", "next-de", [48, 656, 499, 56], "back-next-de"),
  ]]], grouped: [["group-section", "Section drawing / Schnittzeichnung", ["section-drawing", "section-arrow", "section-measure-label"]]] });

  const bc = "layer-back-content";
  const back = page({ id: "back", name: "Back cover / Rückseite", spread: "spread-back", parent: "parent-left", overrides: "rule-left _ false _", rows: [[bc, "Content / Inhalt", [
    text(bc)("back-continued", "continued", [48, 62, 499, 28]),
    text(bc)("back-next-en", "next-en", [48, 104, 240, 168]),
    text(bc)("back-next-de", "next-de", [307, 104, 240, 168]),
    card(bc)("back-logo", "vector", { fit: "contain" }, [217.5, 360, 160, 160], "logo"),
    card(bc)("back-contact", "text", { align: "center", fontSize: 11, markdown: "# Studio Lindenhof\n\nExample address for this demonstration document.\nBeispieladresse für dieses Musterdokument.\n\n**hello@example.org**", padding: 0 }, [97, 548, 401, 130]),
  ]]] });

  return `${source.slice(0, source.indexOf(" paragraph-styles=["))} paragraph-styles=[\n${paragraphs.join("\n")}\n${characters}] stories=[\n${stories.join("\n")}\n${links}${parents}${spreads}] pages=[\n${[cover, idea("en", "spread-idea", "parent-left", false, "english"), idea("de", "spread-idea", "parent-right", true, "german"), place, section, back].join("\n")}\n]\n`;
}

const replace = (value, from, to) => { if (!value.includes(from)) throw new Error(`missing ${from}`); return value.replace(from, () => to); };

function poster() {
  const source = draft("poster").trimEnd();
  const at = source.lastIndexOf("} }\n]");
  return `${source.slice(0, at)}}\n${groups([["group-badge", "Free entry badge / Eintritt frei", ["badge", "badge-text"]]])} }\n]\n`;
}

function performance() {
  const source = draft("performance");
  const start = source.indexOf(" { id=running content=");
  const end = source.indexOf(" { id=p01-title");
  let out = source.slice(0, start) + story("running", "caption", `**Construction log / Bautagebuch**~~  ·  Studio Lindenhof  ·  ${PAGE} / ${PAGES}~~`) + "\n" + source.slice(end);
  out = out.replace(/(overrides \[[^\]]*\] \{\s*)\} \}/g, (_, head) => `${head}}\n${groups([])} }`);
  return `${out.trimEnd()}\n`;
}

const documents = { "📖️brochure": brochure(), "🪧️poster": poster(), "🏋️performance": performance() };

// Fit estimate: greedy word wrap with the faces' advances over the same line slots the flow cursor gives.
function check(name, value) {
  const styles = Object.fromEntries([...value.slice(0, value.indexOf("] character-styles=[")).matchAll(/\{ id=(\S+) name=[^{}]*? font-family="([^"]+)" font-size=([\d.]+) font-weight=\d+ leading=([\d.]+)([^{}]*)\}/g)].map((m) => [m[1], { family: m[2], size: +m[3], leading: +m[4], after: +(m[5].match(/space-after=([\d.]+)/)?.[1] ?? 0), indent: +(m[5].match(/left-indent=([\d.]+)/)?.[1] ?? 0) }]));
  const stories = Object.fromEntries([...value.matchAll(/\{ id=(\S+) content=("(?:\\.|[^"\\])*")\s*style-runs [^{]*\{\s*\d+ \d+ (\S+)/g)].map((m) => [m[1], { text: JSON.parse(m[2]).replace(/\uE000|\uE001/g, "20"), style: styles[m[3]] }]));
  const all = [...value.matchAll(/(rect|text|image|card) id=(\S+) layer-id=\S+([^\n]*)\n\s*bounds \{\s*x=([\d.]+) y=([\d.]+) width=([\d.]+) height=([\d.]+)/g)].map((m) => ({ kind: m[1], id: m[2], rest: m[3], x: +m[4], y: +m[5], w: +m[6], h: +m[7], at: m.index }));
  const pageStarts = [...value.matchAll(/\n \{ id=\S+ name=("[^"]*"|\S+) (spread-id|width)=/g)].map((m) => m.index);
  const pageOf = (frame) => pageStarts.filter((at) => at < frame.at).length;
  const threaded = new Set(all.map((frame) => frame.rest.match(/thread-next=(\S+)/)?.[1]));
  for (const head of all.filter((frame) => frame.kind === "text" && !threaded.has(frame.id))) {
    const storyId = head.rest.match(/story-id=(\S+)/)[1];
    const { text: content, style } = stories[storyId];
    const face = fonts[style.family];
    const paragraphs = content.split("\n").map((p) => p.split(" "));
    let paragraphAt = 0, wordAt = 0, frame = head, used = [];
    while (frame && paragraphAt < paragraphs.length) {
      const obstacles = all.filter((o) => pageOf(o) === pageOf(frame) && o.at > frame.at && o.x < frame.x + frame.w && o.x + o.w > frame.x && o.y < frame.y + frame.h && o.y + o.h > frame.y);
      let drop = 0, row = 0;
      while (paragraphAt < paragraphs.length && (row + 1) * style.leading + drop <= frame.h + 1e-6) {
        const top = frame.y + row * style.leading + drop;
        let slots = [[frame.x, frame.x + frame.w]];
        for (const o of obstacles) if (o.y < top + style.leading && o.y + o.h > top) slots = slots.flatMap(([a, b]) => [[a, Math.min(b, o.x)], [Math.max(a, o.x + o.w), b]]).filter(([a, b]) => b - a >= style.leading * 3);
        for (const [a, b] of slots) {
          if (paragraphAt >= paragraphs.length) break;
          const words = paragraphs[paragraphAt];
          let line = words[wordAt++];
          while (wordAt < words.length && face.getAdvanceWidth(`${line} ${words[wordAt]}`, style.size) * 1.03 <= b - a - style.indent) line += ` ${words[wordAt++]}`;
          if (face.getAdvanceWidth(line, style.size) > b - a - style.indent) console.log(`  ${name} ${frame.id}: "${line}" is wider than its line`);
          if (wordAt === words.length) { paragraphAt++; wordAt = 0; drop += style.after; }
        }
        row++;
      }
      used.push(`${frame.id} ${row}/${Math.floor(frame.h / style.leading)}`);
      const next = frame.rest.match(/thread-next=(\S+)/)?.[1];
      frame = next && all.find((o) => o.id === next);
    }
    if (paragraphAt < paragraphs.length) console.log(`OVERSET ${name} ${storyId}: ${paragraphs.slice(paragraphAt).flat().length - wordAt} words left`);
    else if (process.argv.includes("--verbose") && name.includes("brochure")) console.log(`  ${storyId}: ${used.join(", ")}`);
  }
  console.log(name, "frames", all.length, "pages", (value.match(/ spread-id=/g) ?? []).length, "bytes", bytes(value));
}

for (const [folder, value] of Object.entries(documents)) {
  check(folder, value);
  mkdirSync(join(assets, folder), { recursive: true });
  writeFileSync(join(assets, folder, "🗣️.dsl.semio"), value);
}
