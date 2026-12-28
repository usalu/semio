// @vitest-environment jsdom
/** 🧪️ Annotation layout, gestures and markup against shared cases, checked by ajv, colord, dom-accessibility-api and axe-core. */

import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import Ajv2020 from "ajv/dist/2020.js";
import axe from "axe-core";
import { colord, extend } from "colord";
import a11yPlugin from "colord/plugins/a11y";
import mixPlugin from "colord/plugins/mix";
import { computeAccessibleName } from "dom-accessibility-api";
import { afterEach, describe, expect, it, vi } from "vitest";
import contentCases from "../../../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🗒️annotations/🧫️cases.json";
import schema from "../../../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🗒️annotations/🔣️.json";
import overlay from "../../../../🧪️tests/overlay-layout.json";
import fixture from "../🧫️fixtures/🔣️.json";
import labels from "../🗣️labels/🔣️.json";
import { AnnotationLayer } from "../🖱️layer/🟦️.tsx";
import { ANNOTATION_COLORS, ANNOTATION_HUES, ANNOTATION_TINT, annotationBox, annotationCreateKey, annotationFragment, annotationKeyIntent, annotationLook, annotationMembers, annotationScope, boxIndex, newAnnotation, nodeBoxes, overlaps, parseAnnotations, screenRect, withoutAnnotations, type Annotation } from "../🟦️.ts";

extend([a11yPlugin, mixPlugin]);
afterEach(cleanup);

const annotations = fixture.annotations as Annotation[];
const byId = (id: string) => annotations.find((annotation) => annotation.id === id)!;
const boxes = nodeBoxes(fixture.nodes);
const capabilitiesJson = JSON.stringify({ engine: "flow", annotations });

describe("annotation data", () => {
  it("matches the schema and the projection of the content nodes", () => {
    const validate = new Ajv2020().compile(schema);
    const fallback = { canvasComment: [240, 80], canvasFrame: [320, 200] } as Record<string, number[]>;
    const projected = contentCases.content.nodes.filter((node) => node.kind in fallback).map((node) => {
      const held = new Map(node.params.map((param) => [param.key, param.value]));
      const size = (key: string, other: number) => (Number(held.get(key)) >= 40 && Number(held.get(key)) <= 20000 ? Number(held.get(key)) : other);
      const color = held.get("color") ?? "";
      return { id: node.id, kind: node.kind, x: node.position.x, y: node.position.y, width: size("width", fallback[node.kind]![0]!), height: size("height", fallback[node.kind]![1]!), text: node.label, color: (ANNOTATION_COLORS as readonly string[]).includes(color) ? color : "neutral" };
    });
    expect(projected).toEqual(contentCases.annotations);
    expect(validate(contentCases.annotations)).toBe(true);
    expect(validate(annotations)).toBe(true);
    expect(parseAnnotations(JSON.stringify({ annotations: contentCases.annotations }))).toEqual(contentCases.annotations);
    expect(withoutAnnotations(capabilitiesJson)).toBe(JSON.stringify({ engine: "flow" }));
  });
});

describe("annotation layout", () => {
  it("carries what a frame holds when the drag starts", () => {
    for (const [id, members] of Object.entries(fixture.members)) expect(annotationMembers(byId(id), boxes, annotations)).toEqual(members);
  });

  it("finds through its grid what a full scan finds", () => {
    const many = Array.from({ length: 2000 }, (_, at) => ({ id: `n${at}`, left: (at % 50) * 200, top: Math.floor(at / 50) * 120, width: 100, height: 60 }));
    const index = boxIndex(many);
    for (const rect of [{ left: 0, top: 0, width: 500, height: 300 }, { left: 4000, top: 2000, width: 1200, height: 800 }, { left: -900, top: -900, width: 100, height: 100 }, { left: 0, top: 0, width: 1e6, height: 1e6 }])
      expect(index(rect)).toEqual(many.filter((box) => overlaps(box, rect)));
  });

  it("chooses level, size and text per zoom and never writes over a node", () => {
    const near = boxIndex(boxes);
    for (const row of fixture.looks) {
      const look = annotationLook(byId(row.annotation), { x: 0, y: 0, zoom: row.zoom }, fixture.size, near);
      expect([row.annotation, row.zoom, look.level, look.px, look.lines, look.text?.shown ?? null]).toEqual([row.annotation, row.zoom, row.level, row.px, row.lines, row.shown]);
    }
    const covering = [{ id: "over", left: -100, top: -100, width: 400, height: 60 }];
    for (const zoom of [0.5, 1, 2]) {
      const camera = { x: 0, y: 0, zoom };
      for (const annotation of annotations) {
        const { text } = annotationLook(annotation, camera, fixture.size, boxIndex([...boxes, ...covering]));
        if (text) for (const box of [...boxes, ...covering]) expect(overlaps(text, screenRect(box, camera, fixture.size))).toBe(false);
      }
    }
  });

  it("keeps borders and texts readable in light and dark", () => {
    for (const theme of ["light", "dark"] as const) {
      const background = fixture.backgrounds[theme];
      for (const color of ANNOTATION_COLORS) {
        expect(colord(ANNOTATION_HUES[color]).contrast(background), `${color} border on ${theme}`).toBeGreaterThanOrEqual(3);
        const surface = colord(background).mix(ANNOTATION_HUES[color], ANNOTATION_TINT).toHex();
        expect(colord(fixture.foregrounds[theme]).contrast(surface), `${color} text on ${theme}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("names every label in both languages", () => {
    const rows = [...Object.entries(labels).filter(([key]) => key !== "colors").map(([, row]) => row), ...Object.values(labels.colors)] as { en: string; de: string }[];
    for (const row of rows) expect(Boolean(row.en && row.de)).toBe(true);
    expect(Object.keys(labels.colors)).toEqual([...ANNOTATION_COLORS]);
  });
});

describe("annotation gestures", () => {
  it("takes a frame's members along unless some are picked or Alt is held", () => {
    for (const row of fixture.scopes) expect(annotationScope("frame-a", fixture.members["frame-a"], row.selected, row.alt)).toEqual(row.expected);
    const frame = byId("frame-a");
    expect(annotationKeyIntent({ key: "x", ctrlKey: true }, frame, fixture.members["frame-a"], "g", ["in"])).toEqual({ type: "cut", ids: ["frame-a", "in"] });
    expect(annotationKeyIntent({ key: "ç", code: "KeyC", metaKey: true, altKey: true }, frame, fixture.members["frame-a"], "g")).toEqual({ type: "copy", ids: ["frame-a"] });
  });

  it("turns keys into rows", () => {
    for (const row of fixture.keys) {
      const intent = annotationKeyIntent(row, byId("frame-b"), annotationMembers(byId("frame-b"), boxes, annotations), "g");
      expect(intent === null ? null : intent.type === "rows" ? intent.operations : intent.type).toEqual(row.expected);
    }
    expect([annotationCreateKey({ key: "c" }), annotationCreateKey({ key: "C", shiftKey: true }), annotationCreateKey({ key: "c", metaKey: true })]).toEqual(["canvasComment", "canvasFrame", null]);
  });

  it("places a frame around the chosen nodes and copies it as a fragment", () => {
    const frame = newAnnotation("canvasFrame", { x: 0, y: 0 }, boxes.slice(0, 2), "Frame", "t");
    expect(boxes.slice(0, 2).every((box) => annotationMembers(frame, boxes, [frame]).includes(box.id))).toBe(true);
    const fragment = JSON.parse(annotationFragment(frame));
    expect([fragment.schema, fragment.nodes[0].kind, fragment.nodes[0].label, fragment.edges]).toEqual(["s.flow.clipboard", "canvasFrame", "Frame", []]);
    expect(annotationBox(frame)).toEqual({ id: "frame-t", left: -74, top: -70, width: 438, height: 124 });
  });
});

describe("annotation layer", () => {
  const props = { capabilitiesJson, nodes: fixture.nodes, selection: [], camera: { x: 0, y: 0, zoom: 1 }, size: fixture.size, editable: true, language: "de", request: null, onRequested: () => {} };

  it("keeps help, focus and editor controls in the originating graph", () => {
    const { container } = render(<>{overlay.locales.map(language => <AnnotationLayer key={language} {...props} language={language} onEdit={vi.fn()} />)}</>);
    const layers = [...container.querySelectorAll("[data-graph-annotations]")];
    const entries = layers.map(layer => layer.querySelector<HTMLButtonElement>("[data-annotation-entry]")!);
    expect(new Set(entries.map(entry => entry.getAttribute("aria-describedby"))).size).toBe(overlay.annotation.entries);
    for (const [index, entry] of entries.entries()) {
      const layer = layers[index]!;
      expect(layer.contains(document.getElementById(entry.getAttribute("aria-describedby")!))).toBe(true);
      entry.focus();
      fireEvent.keyDown(entry, { key: "Enter" });
      const form = layer.querySelector("form")!;
      expect(form.hasAttribute(overlay.frame)).toBe(true);
      expect(form.querySelectorAll(`[${overlay.cell}] input[type=radio]`)).toHaveLength(overlay.annotation.colors);
      expect(form.querySelectorAll(`button[${overlay.cell}]`)).toHaveLength(overlay.annotation.actions);
      fireEvent.keyDown(form.querySelector("textarea")!, { key: overlay.annotation.returnKey });
      expect(document.activeElement).toBe(entry);
    }
  });

  it("lists every annotation by name, passes axe and edits by keyboard", async () => {
    const onEdit = vi.fn();
    const { container } = render(<AnnotationLayer {...props} onEdit={onEdit} />);
    const entries = [...container.querySelectorAll<HTMLButtonElement>("[data-annotation-entry]")];
    expect(entries.map((entry) => computeAccessibleName(entry))).toEqual(annotations.map((annotation) => `${annotation.kind === "canvasFrame" ? "Rahmen" : "Kommentar"}: ${annotation.text.replace("\n", " ")}`));
    fireEvent.keyDown(entries[0]!, { key: "ArrowDown" });
    expect(onEdit.mock.calls[0]![0][0]).toMatchObject({ operation: "moveFrame", nodeId: "frame-a", dx: 0, dy: 10 });
    fireEvent.keyDown(entries[0]!, { key: "Enter" });
    fireEvent.change(container.querySelector("textarea")!, { target: { value: "Eingaben" } });
    fireEvent.click(container.querySelector("input[aria-label='Grün']")!);
    fireEvent.submit(container.querySelector("form")!);
    expect(onEdit.mock.calls[1]![0]).toEqual([{ operation: "setNodeParam", nodeId: "frame-a", key: "text", value: "Eingaben" }, { operation: "setNodeParam", nodeId: "frame-a", key: "color", value: "green" }]);
    fireEvent.keyDown(entries[0]!, { key: "Enter" });
    expect((await axe.run(container, { rules: { "color-contrast": { enabled: false }, region: { enabled: false } } })).violations).toEqual([]);
  });

  it("moves a frame with its contents as one row and reads only when not editable", () => {
    const onEdit = vi.fn();
    const { container, rerender } = render(<AnnotationLayer {...props} onEdit={onEdit} />);
    const handle = container.querySelector("[data-annotation-handle='frame-a']")!;
    const pointer = (type: string, init: MouseEventInit) => fireEvent(handle, new MouseEvent(type, { bubbles: true, ...init }));
    pointer("pointerdown", { button: 0, clientX: 10, clientY: 10 });
    pointer("pointermove", { clientX: 40, clientY: 30 });
    expect([...container.querySelectorAll("[data-annotation-carried]")].map((element) => element.getAttribute("data-annotation-carried"))).toEqual(["in", "edge"]);
    pointer("pointerup", {});
    expect(onEdit.mock.calls).toEqual([[[expect.objectContaining({ operation: "moveFrame", nodeId: "frame-a", dx: 30, dy: 20 })]]]);
    rerender(<AnnotationLayer {...props} editable={false} onEdit={onEdit} />);
    expect(container.querySelector("[data-annotation-handle]")).toBeNull();
    fireEvent.keyDown(container.querySelector("[data-annotation-entry='frame-a']")!, { key: "Delete" });
    expect(container.querySelectorAll("[data-annotation-entry]")).toHaveLength(annotations.length);
    expect(onEdit).toHaveBeenCalledTimes(1);
  });


  it("routes keyboard intents without editing a read-only annotation", () => {
    for (const row of fixture.keyRoutes) {
      const onEdit = vi.fn(), onClipboard = vi.fn();
      const mounted = render(<AnnotationLayer {...props} editable={row.editable} onEdit={onEdit} onClipboard={onClipboard} />);
      fireEvent.keyDown(mounted.container.querySelector("[data-annotation-entry='frame-a']")!, {key:row.key,ctrlKey:row.ctrlKey ?? false});
      expect(onEdit.mock.calls[0]?.[0]?.[0]?.operation ?? null).toBe(row.operation);
      expect(onClipboard.mock.calls[0]?.[0] ?? null).toBe(row.clipboard);
      expect(Boolean(mounted.container.querySelector("[data-annotation-editor='frame-a']"))).toBe(row.editor);
      mounted.unmount();
    }
  });

  it("creates from the canvas key and opens the editor on what arrived", () => {
    const onEdit = vi.fn(), onRequested = vi.fn();
    const tree = (json: string, request: { kind: "canvasComment"; known: Set<string> } | null) => (
      <div role="application" aria-label="graph"><AnnotationLayer {...props} capabilitiesJson={json} request={request} onRequested={onRequested} onEdit={onEdit} /></div>
    );
    const { container, rerender } = render(tree(capabilitiesJson, null));
    fireEvent.keyDown(container.firstElementChild!, { key: "c" });
    expect(onEdit.mock.calls[0]![0][0].operation).toBe("paste");
    const arrived = JSON.stringify({ annotations: [...annotations, { ...byId("comment-b"), id: "comment-new" }] });
    rerender(tree(arrived, { kind: "canvasComment", known: new Set(annotations.map((annotation) => annotation.id)) }));
    expect(container.querySelector("[data-annotation-editor='comment-new']")).not.toBeNull();
    expect(onRequested).toHaveBeenCalled();
  });
});
