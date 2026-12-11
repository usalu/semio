/** 🤐️ Subject of the textless depiction: textless options carry no language, every view draws without a text item and text asked of them fails; the drawn scenes go to the python-jsonschema oracle (🐍️.py).
 * @see ./🥒️.feature */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { VIEWS, type DepictionOptions, type DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, depictAll, textlessDepictionOptions } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { sampleState, unchecked } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

const state = sampleState("stand", 50);
const texts = (scene: DrawingScene): string[] => scene.layers.flatMap((layer) => layer.items.flatMap((item) => (item.kind === "text" ? [item.text] : [])));
const dump = (scene: DrawingScene) => scene.layers.map((layer) => ({ id: layer.id, items: layer.items.map((item) => ({ kind: item.kind, ...(item.kind === "text" ? { text: item.text } : {}) })) }));
const drawn = (scene: DrawingScene): boolean => scene.layers.some((layer) => layer.items.length > 0);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "textless-options": {
      subject: () => {
        const options = textlessDepictionOptions("realistic", "forces", 50);
        assert.equal("language" in options, false);
        assert.deepEqual(options.annotations, { dimensions: false, scaleBar: false, legend: false, labels: false, ground: true });
        assert.equal(options.diagrams.freeBody, false);
        return { raw: JSON.stringify(options), projection: { hasLanguage: "language" in options, annotations: options.annotations, freeBody: options.diagrams.freeBody } };
      },
    },
    "views-without-text": {
      subject: () => {
        const scenes = Object.fromEntries(VIEWS.map((view) => [view, depict(state, unchecked(textlessDepictionOptions("realistic", view, 50)))]));
        return { raw: JSON.stringify(Object.fromEntries(VIEWS.map((view) => [view, dump(scenes[view]!)]))), projection: Object.fromEntries(VIEWS.map((view) => [view, { textItems: texts(scenes[view]!).length, drawn: drawn(scenes[view]!) }])) };
      },
    },
    "all-views-at-once": {
      subject: () => {
        const { view: _view, ...options } = unchecked(textlessDepictionOptions("realistic", "dark-line", 50));
        const scenes = depictAll(state, options);
        return { raw: JSON.stringify(Object.fromEntries(VIEWS.map((view) => [view, dump(scenes[view])]))), projection: Object.fromEntries(VIEWS.map((view) => [view, { textItems: texts(scenes[view]).length, drawn: null }])) };
      },
    },
    "forced-text-fails": {
      subject: () => {
        const forced = { ...textlessDepictionOptions("realistic", "dark-line", 50), annotations: { dimensions: false, scaleBar: false, legend: false, labels: true, ground: true } } as unknown as DepictionOptions;
        assert.throws(() => depict(state, unchecked(forced)), /textless depiction has no language/u);
        return { projection: { fails: true, message: "textless depiction has no language" } };
      },
    },
    "type-refusal": {
      subject: () => {
        // @ts-expect-error a textless depiction cannot switch labels on
        const labelled: DepictionOptions = { ...textlessDepictionOptions("realistic", "dark-line", 50), annotations: { dimensions: false, scaleBar: false, legend: false, labels: true, ground: true } };
        // @ts-expect-error a textless depiction cannot draw the free-body inset
        const inset: DepictionOptions = { ...textlessDepictionOptions("realistic", "forces", 50), diagrams: { axial: false, shear: false, moment: true, freeBody: true } };
        assert.equal([labelled, inset].length, 2);
        return { projection: { refusedByType: 2 } };
      },
    },
    "textual-language": {
      subject: () => {
        const en = texts(depict(state, unchecked(defaultDepictionOptions("realistic", "dark-line", "en", 50))));
        const de = texts(depict(state, unchecked(defaultDepictionOptions("realistic", "dark-line", "de", 50))));
        assert.ok(en.length > 0);
        assert.ok(en.some((t) => /^\d+\.\d+ m$/u.test(t)));
        assert.ok(de.some((t) => /^\d+,\d+ m$/u.test(t)));
        return { raw: JSON.stringify({ en, de }), projection: { hasText: en.length > 0, englishDot: en.some((t) => /^\d+\.\d+ m$/u.test(t)), germanComma: de.some((t) => /^\d+,\d+ m$/u.test(t)) } };
      },
    },
    "carries-language": {
      subject: () => {
        const options = defaultDepictionOptions("realistic", "thermal", "de", 50);
        assert.equal(options.language, "de");
        return { raw: JSON.stringify({ language: options.language }), projection: { language: options.language } };
      },
    },
  },
});
