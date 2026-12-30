/** 🔤️ Checks authored bilingual scalars and visible outlines with independent PDF.js, OpenType and SVG readers. */
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { createCanvas, DOMMatrix, ImageData, Path2D } from "@napi-rs/canvas";
import opentype from "opentype.js";
import sharp from "sharp";
import { XMLParser, XMLValidator } from "fast-xml-parser";
Object.assign(globalThis, {DOMMatrix, ImageData, Path2D});
const {getDocument} = await import("pdfjs-dist/legacy/build/pdf.mjs");

const [fixture, folder, mode = "--witness"] = process.argv.slice(2);
const law = JSON.parse(await readFile(fixture, "utf8"));
const [width, height] = law.page;
const read = file => readFile(join(folder, file));
const fontBytes = await read("font.ttf");
const font = opentype.parse(fontBytes.buffer.slice(fontBytes.byteOffset, fontBytes.byteOffset + fontBytes.byteLength));
const fontName = String(await read("font-name.txt"));
const scaled = await Promise.all(["descriptor", "encoding", "to-unicode", "text-prefix", "text-suffix", "cid-widths", "advances"]
    .map(async field => String(await read(field + ".txt"))));
const [descriptor, nativeEncoding, toUnicode, prefix, suffix, nativeWidths, advances] = scaled;
const [, first, last, firstCid] = nativeEncoding.match(/1 begincidrange\n<([0-9A-F]+)> <([0-9A-F]+)> (\d+)\nendcidrange/u);
const [, defaultWidth, zeroCidFrom, zeroCidTo] = nativeWidths.match(/\/DW (\d+) \/W \[(\d+) (\d+) 0\]/u);
const zeroFrom = Number.parseInt(first, 16);
const zeroTo = Number.parseInt(last, 16);
assert.deepEqual([zeroCidFrom, zeroCidTo].map(Number), [Number(firstCid), Number(firstCid) + zeroTo - zeroFrom]);
for (let point = 0; point < advances.length; point++) {
    const zero = point >= zeroFrom && point <= zeroTo;
    assert.equal(advances[point], zero ? "0" : "1");
    if (zero) assert.match(String.fromCodePoint(point), /\p{Mn}/u);
}
const portablePath = resolve(dirname(fixture), "../../📕️pdf-png-and-package-encoding/🔤️unicode/🟦️.ts");
const portable = await import(pathToFileURL(portablePath).href);
assert.equal(portable.PDF_ENCODING_CMAP, nativeEncoding);
assert.equal(portable.PDF_SEMANTIC_CID_WIDTHS, nativeWidths);
for (let point = 0; point < advances.length; point++) {
    assert.equal(portable.pdfSemanticScalarAdvances(String.fromCodePoint(point)), advances[point] === "1");
}
const results = [];
const rendered = new Map();

for (const test of law.case) {
    assert.equal(test.text.normalize(test.form), test.text);
    const normalized = test.text.normalize("NFC");
    assert.ok([...normalized].every(scalar => font.charToGlyphIndex(scalar) !== 0), "All visible normalized scalars have a bundled glyph");
    let pdf, svg, legacyPdf;
    if (mode === "--mounted") {
        pdf = await read(`localized-${test.id}.pdf`);
        svg = await read(`localized-${test.id}.svg`);
    } else {
        const path = font.getPath(normalized, 12, 46, 22);
        svg = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><rect width="100%" height="100%" fill="white"/>${path.toSVG(5)}</svg>`);
        const paint = visibleOutline(path);
        pdf = buildPdf(paint, test.text);
        legacyPdf = buildPdf(paint, test.text, true);
        await writeFile(join(folder, `witness-${test.id}.pdf`), pdf);
        if (test.id === "de-nfd") await writeFile(join(folder, "legacy-de-nfd.pdf"), legacyPdf);
        await writeFile(join(folder, `witness-${test.id}.svg`), svg);
    }
    const observed = await observePdf(pdf, test);
    let legacyRaw;
    if (legacyPdf) {
        const legacy = await observePdf(legacyPdf, test, true);
        legacyRaw = legacy.raw;
        if (test.form === "NFD") {
            assert.notEqual(legacyRaw, test.text, "Reproduces the old synthetic spacing on decomposed copy");
        } else {
            assert.equal(legacyRaw, test.text);
        }
        assert.deepEqual(legacy.pixels, observed.pixels, "Invisible-text spacing repair leaves every visible PDF pixel identical");
    }
    const markup = svg.toString("utf8");
    assert.equal(XMLValidator.validate(markup), true);
    const {svg: xml} = new XMLParser({ignoreAttributes:false, removeNSPrefix:false}).parse(markup);
    assert.ok(xml && xml.path, "SVG contains independently parsed outline geometry");
    const svgSelectableText = hasSvgText(xml);
    const svgRaster = await sharp(svg).flatten({background:"white"}).ensureAlpha().raw().toBuffer({resolveWithObject:true});
    assert.deepEqual([svgRaster.info.width, svgRaster.info.height], [width, height]);
    const svgInk = inkBox(svgRaster.data);
    assert.ok(svgInk.every((edge, axis) => Math.abs(edge - observed.ink[axis]) <= 2), `different PDF and SVG ink bounds for ${test.id}`);
    const old = rendered.get(test.locale);
    if (old) {
        assert.deepEqual(old.svgInk, svgInk, "Canonical spelling variants keep the ink boundary");
        assert.deepEqual(old.ink, observed.ink);
        assert.ok(old.copyExtent.every((edge, index) => Math.abs(edge - observed.copyExtent[index]) < 0.02), "Canonical forms have the same physical copy position and line extent");
        if (mode === "--witness") assert.deepEqual(old.svgRaster, svgRaster.data);
    } else {
        rendered.set(test.locale, {svgInk, ink: observed.ink, copyExtent: observed.copyExtent, svgRaster: svgRaster.data});
    }
    results.push({case:test.id, raw:observed.raw, defaultText:observed.defaultText,
        font:observed.font, marked:observed.marked, copyExtent:observed.copyExtent, legacyRaw, pdfInk:observed.ink, svgInk, svgSelectableText});
}
console.log(JSON.stringify({mode, results}));

function hasSvgText(node) {
    return node !== null && typeof node === "object"
        && (Object.hasOwn(node, "text") || Object.values(node).some(hasSvgText));
}

function buildPdf(paint, text, legacy = false) {
    const encoding = legacy ? nativeEncoding.replace(/1 begincidrange\n[^\n]*\nendcidrange\n/u, "") : nativeEncoding;
    const widths = legacy ? "/DW 1000" : nativeWidths;
    const stream = (body, extra = "") => {
        body = Buffer.from(body);
        return Buffer.concat([Buffer.from(`<< /Length ${body.length} ${extra} >>\nstream\n`), body, Buffer.from("\nendstream")]);
    };
    let position = 12;
    let semantic = "";
    const segmenter = new Intl.Segmenter("und", {granularity:"grapheme"});
    for (const {segment} of segmenter.segment(text)) {
        const size = 22;
        const advance = font.getAdvanceWidth(segment.normalize("NFC"), size);
        const scalars = [...segment];
        const advancing = legacy ? scalars.length : scalars.filter(scalar => advances[scalar.codePointAt(0)] !== "0").length;
        const horizontal = advance * 100 / (size * Math.max(1, advancing));
        const declared = scalars.reduce((sum, scalar) => {
            const point = scalar.codePointAt(0);
            return sum + (legacy || point < zeroFrom || point > zeroTo ? Number(defaultWidth) : 0);
        }, 0) * (size / 1000) * (horizontal / 100);
        assert.ok(Math.abs(declared - advance) < 1e-8, "Declared PDF widths reproduce the shaped cluster advance");
        const hex = scalars.map(char => char.codePointAt(0).toString(16).padStart(8, "0")).join("");
        semantic += prefix + `q 0 0 0 rg BT /F1 ${size} Tf 3 Tr ${horizontal} Tz 1 0 0 1 ${position} ${height - 46} Tm <${hex}> Tj ET Q\n` + suffix;
        position += advance;
    }
    const objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [7 0 R] /Count 1 >>",
        `<< /Type /Font /Subtype /Type0 /BaseFont /${fontName} /Encoding 11 0 R /ToUnicode 10 0 R /DescendantFonts [4 0 R] >>`,
        `<< /Type /Font /Subtype /CIDFontType2 /BaseFont /${fontName} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 5 0 R ${widths} /CIDToGIDMap /Identity >>`,
        descriptor,
        stream(fontBytes, `/Length1 ${fontBytes.length}`),
        `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Resources << /Font << /F1 3 0 R >> >> /Contents 8 0 R >>`,
        stream(semantic + paint),
        "<< >>",
        stream(toUnicode),
        stream(encoding),
    ];
    const parts = [Buffer.from("%PDF-1.4\n")];
    const offsets = [0];
    let length = parts[0].length;
    for (const [ordinal, object] of objects.entries()) {
        offsets.push(length);
        const bytes = Buffer.concat([Buffer.from(`${ordinal + 1} 0 obj\n`), Buffer.from(object), Buffer.from("\nendobj\n")]);
        length += bytes.length;
        parts.push(bytes);
    }
    parts.push(Buffer.from(`xref\n0 ${offsets.length}\n0000000000 65535 f \n${offsets.slice(1).map(offset => String(offset).padStart(10,"0") + " 00000 n \n").join("")}trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
    return Buffer.concat(parts);
}

async function observePdf(bytes, test, legacy = false) {
    assert.ok(bytes.includes(fontBytes), "Exact immutable FontFile2 bytes appear in the export");
    if (!legacy) {
        assert.ok(bytes.includes(Buffer.from(nativeEncoding)), "Actual PDF uses the audited code-to-CID mapping");
        assert.ok(bytes.includes(Buffer.from(nativeWidths)), "Actual PDF declares the audited invisible widths");
    }
    const pdf = await getDocument({data:new Uint8Array(bytes), fontExtraProperties:true, disableFontFace:true, useSystemFonts:false,
        stopAtErrors:true, isEvalSupported:false}).promise;
    try {
        const page = await pdf.getPage(1);
        assert.deepEqual(page.view, [0,0,width,height]);
        const strict = await page.getTextContent({includeMarkedContent:true, disableNormalization:true});
        const raw = strict.items.map(item => item.str || "").join("");
        if (!legacy) assert.equal(raw, test.text, `exact authored PDF copy for ${test.id}`);
        const defaultText = (await page.getTextContent()).items.map(item => item.str || "").join("");
        if (!legacy) assert.equal(defaultText.normalize("NFC"), test.text.normalize("NFC"), `default PDF copy for ${test.id}`);
        const marked = strict.items.filter(item => item.tag === "SemioLayoutText").length;
        assert.ok(marked > 0);
        const canvas = createCanvas(width, height);
        const context = canvas.getContext("2d");
        await page.render({canvasContext:context, viewport:page.getViewport({scale:1}), background:"rgb(255,255,255)"}).promise;
        const face = page.commonObjs.get(strict.items.find(item => item.fontName).fontName);
        assert.equal(face.name, fontName);
        assert.equal(face.missingFile, false);
        const textSpans = strict.items.filter(item => item.str);
        const copyExtent = [Math.min(...textSpans.map(item => item.transform[4])),
            Math.max(...textSpans.map(item => item.transform[4] + item.width))];
        const pixels = context.getImageData(0,0,width,height).data;
        return {raw, defaultText, font:face.name, marked, copyExtent, ink:inkBox(pixels), pixels};
    } finally { await pdf.destroy(); }
}

function visibleOutline(path) {
    let output = "0 0 0 rg\n";
    let p = [0,0], first = [0,0];
    const pair = ([x,y]) => `${x.toFixed(5)} ${(height-y).toFixed(5)}`;
    for (const move of path.commands) {
        const end = [move.x, move.y];
        if (move.type === "M") { output += pair(end) + " m\n"; first = end; }
        else if (move.type === "L") output += pair(end) + " l\n";
        else if (move.type === "C") output += `${pair([move.x1, move.y1])} ${pair([move.x2, move.y2])} ${pair(end)} c\n`;
        else if (move.type === "Q") {
            const q = [move.x1, move.y1];
            const a = p.map((coord,i) => coord + (q[i]-coord)*2/3);
            const b = end.map((coord,i) => coord + (q[i]-coord)*2/3);
            output += `${pair(a)} ${pair(b)} ${pair(end)} c\n`;
        } else if (move.type === "Z") { output += "h\n"; p = first; continue; }
        p = end;
    }
    return output + "f\n";
}

function inkBox(rgba) {
    const box = [width,height,-1,-1];
    for (let y=0;y<height;y++) for (let x=0;x<width;x++) {
        const at = (y*width+x)*4;
        if (rgba[at] < 210 && rgba[at+3] > 170) {
            box[0]=Math.min(box[0],x); box[1]=Math.min(box[1],y);
            box[2]=Math.max(box[2],x); box[3]=Math.max(box[3],y);
        }
    }
    assert.ok(box[2] > box[0] && box[3] > box[1], "Document paints readable ink");
    return box;
}
