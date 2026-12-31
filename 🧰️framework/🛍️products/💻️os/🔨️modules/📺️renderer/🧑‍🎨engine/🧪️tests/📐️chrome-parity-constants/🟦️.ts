import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, test } from "vitest";
import { createElement } from "react";
import { render } from "@testing-library/react";
import { TransientNotice } from "../../🧱️elements/🏛️ShellHost/🍞️transient-notice/🟦️.tsx";
import widths from "../../../../../../../🔨️modules/🖱️ui/🧬️schema/📐️chrome-parity-constants/🧫️toast-widths.json";
import constants from "../../../../../../../🔨️modules/🖱️ui/🧬️schema/📐️chrome-parity-constants/🧮️values.json";
import schema from "../../../../../../../🔨️modules/🖱️ui/🧬️schema/📐️chrome-parity-constants/🔣️.json";
import { ARTIFACT_CREATION_PROGRESS_TEXT_V1 } from "../../🧱️elements/🏛️ShellHost/🌱️artifact-creation/🟦️.tsx";
import { SHELL_ROUTE_ADMISSION_LABELS } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";

const elements = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "🧱️elements");
const source = (...path: string[]): string => readFileSync(join(elements, ...path), "utf8");
const uiSource = (...path: string[]): string => readFileSync(join(elements, "..", "..", "..", "..", "..", "..", "🔨️modules", "🖱️ui", ...path), "utf8");

describe("📐️ chrome parity constants", () => {
  test("the values carry exactly the keys the schema requires", () => {
    for (const key of schema.required) expect(constants).toHaveProperty(key);
    const { $schema, ...sections } = schema.properties;
    for (const section of Object.keys(sections) as (keyof typeof sections)[]) {
      expect(Object.keys(constants[section]).sort()).toEqual([...sections[section].required].sort());
    }
  });

  test("the ShellHost stacks keep the widths and anchors the schema's rem and fractions describe", () => {
    const host = source("🏛️ShellHost", "🟦️.tsx");
    expect(host).toContain(`max-w-[${constants.statusStacks.artifactCreationMaxWidthRem}rem]`);
    expect(host.match(/max-w-\[90vw\]/g)?.length).toBe(2);
    expect(constants.statusStacks.routeAdmissionMaxWidthFraction).toBe(0.9);
    expect(constants.statusStacks.installMaxWidthFraction).toBe(0.9);
    expect(host).toContain('className="top-workbench left-1/2 -translate-x-1/2"');
    expect(host).toContain('className="top-workbench left-1/2 mt-double -translate-x-1/2"');
    expect(host).toContain('className="top-workbench left-double max-w-[28rem]"');
  });

  test("the transient notice centers within the shared width bounds", () => {
    const view = render(createElement(TransientNotice, { notice: { id: 1, kind: "warning", message: "Long notice", held: true }, closeLabel: "Close", onClose() {} }));
    try {
      const notice = view.getByRole("alert");
      expect(notice.classList.contains("left-1/2")).toBe(true);
      expect(notice.classList.contains("-translate-x-1/2")).toBe(true);
      const maximum = notice.style.maxWidth.match(/^min\(([\d.]+)%,\s*([\d.]+)rem\)$/u);
      expect(maximum).not.toBeNull();
      const [, fraction, rem] = maximum!;
      for (const row of widths) expect(Math.min(row.workbench * Number(fraction) / 100, Number(rem) * constants.statusStacks.remPx)).toBe(row.maximum);
    } finally { view.unmount(); }
  });

  test("the panel tab bar's insert slot and nest are drop places, tinted by the shared places cases", () => {
    const bar = uiSource("🧱️elements", "🧭️PanelTabBar", "🟦️.tsx");
    expect(bar).toContain("dropPlaceAttributes(");
    expect(bar).toContain("insertSlot(");
    expect(bar).not.toMatch(/\bw-0\.5\b|bg-accent\/20/);
    expect(uiSource("🎨️styling", "🖌️ui", "🎨️.css")).toMatch(/:root\[data-drag-active\] \[data-drop-place\]\[data-drop-active\][^{]*\{[^}]*var\(--active-base\)/u);
  });

  test("the Rust route-admission and artifact-creation copy is React's", () => {
    expect(SHELL_ROUTE_ADMISSION_LABELS["await-sign-in"].de.length).toBeGreaterThan(0);
    expect(ARTIFACT_CREATION_PROGRESS_TEXT_V1.en.phases.accepted).toBe("The creation request was accepted.");
    const vocab = readFileSync(join(elements, "..", "🎯️targets", "🧊️wgpu", "📖️shell-vocab", "🧵️task-manager-and-route-vocab", "🦀️.rs"), "utf8");
    for (const label of Object.values(SHELL_ROUTE_ADMISSION_LABELS)) {
      expect(vocab).toContain(label.en);
      expect(vocab).toContain(label.de);
    }
  });
});
