/** 🎚️ The controls of the course in the semio idiom: the framework's toggle group, toggle and radio cells for the settings, the buttons, notices, empty states and the dialog render the roles, names and states of the cases of `./🔣️.json`; the stylesheet has no radius, shadow, gap or colour literal; the contrast of every non-text part is computed here and again with `colord`; the settings page is four groups in reading order in both languages.
 *
 * @see ../../🎯️targets/⚛️react/🔨️modules/🪟️chrome/🎚️controls/🟦️.tsx
 * @see ../../🎯️targets/⚛️react/🎨️styles/🎚️controls/🎨️.css
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/radio/
 */

import { fireEvent, render, screen, within } from "@testing-library/react";
import { colord, extend } from "colord";
import a11y from "colord/plugins/a11y";
import { describe, expect, it, vi } from "vitest";
import { LanguageSwitch, PreferencesPanel, courseText, readPreferences, localStore, memoryStorageOrigin } from "@semio-tech/course-react";
import { BodyButton, Dialog, EmptyState, Notice, ProblemNote } from "../../🎯️targets/⚛️react/🔨️modules/🪟️chrome/🟦️.tsx";
import tokenSchema from "../../🧬️schema/🎨️design-tokens/🔣️.json";
import controlsCss from "../../🎯️targets/⚛️react/🎨️styles/🎚️controls/🎨️.css?raw";
import cases from "./🔣️.json";

extend([a11y]);

type Scheme = "light" | "dark";
const colors = tokenSchema.default.colors as Record<string, Record<Scheme, string>>;

function channel(value: number): number {
  const unit = value / 255;
  return unit <= 0.03928 ? unit / 12.92 : ((unit + 0.055) / 1.055) ** 2.4;
}

function ratio(foreground: string, background: string): number {
  const [red, green, blue] = [1, 3, 5].map((at) => channel(Number.parseInt(foreground.slice(at, at + 2), 16)));
  const [br, bg, bb] = [1, 3, 5].map((at) => channel(Number.parseInt(background.slice(at, at + 2), 16)));
  const [light, dark] = [0.2126 * red! + 0.7152 * green! + 0.0722 * blue!, 0.2126 * br! + 0.7152 * bg! + 0.0722 * bb!].sort((a, b) => b - a);
  return (light! + 0.05) / (dark! + 0.05);
}

function rules(css: string): readonly { readonly selector: string; readonly body: string }[] {
  return [...css.replaceAll(/\/\*[\s\S]*?\*\//gu, "").matchAll(/([^{}]+)\{([^{}]*)\}/gu)].map((match) => ({ selector: match[1]!.trim().replaceAll(/\s+/gu, " "), body: match[2]!.trim() }));
}

describe("🎚️ the controls", () => {
  describe("settings choices", () => {
    for (const entry of cases.choices)
      it(`${entry.name}: one pressed cell on one hairline, and a click moves the choice`, () => {
        const text = courseText("en");
        const onChange = vi.fn();
        render(<LanguageSwitch locale="en" text={text} onChange={onChange} />);
        const group = screen.getByRole("radiogroup", { name: text("course.preferences.language") });
        expect(group.hasAttribute("data-shared-border-frame")).toBe(true);
        expect(within(group).getAllByRole("radio").map((radio) => radio.getAttribute("aria-checked"))).toEqual(["true", "false"]);
        fireEvent.click(within(group).getByRole("radio", { name: "Deutsch" }));
        expect(onChange).toHaveBeenCalledWith("de");
      });
  });

  describe("notice, problem and empty state", () => {
    for (const entry of cases.notices)
      it(`a ${entry.tone} notice is announced as ${entry.role}`, () => {
        render(<Notice tone={entry.tone as "info" | "success" | "warning" | "danger"} action={<button type="button">Act</button>}>Words</Notice>);
        const notice = screen.getByRole(entry.role);
        expect(notice.getAttribute("data-tone")).toBe(entry.tone);
        expect(notice.textContent).toContain("Words");
        expect(within(notice).getByRole("button", { name: "Act" })).not.toBeNull();
      });

    it("renders a problem as a danger notice whose detail is collapsed and English, a cell and a band when asked", () => {
      render(<ProblemNote cell band problem={{ message: "Broken", detail: "why" }} text={courseText("de")} />);
      const note = screen.getByRole("alert");
      expect([note.getAttribute("data-tone"), note.hasAttribute("data-shared-border-cell"), note.hasAttribute("data-band")]).toEqual(["danger", true, true]);
      expect(note.querySelector("details code")?.getAttribute("lang")).toBe("en");
    });

    it("renders an empty state as a title, one sentence and an action", () => {
      render(<EmptyState icon="info" title="Nothing yet" action={<button type="button">Start</button>}>Come back later.</EmptyState>);
      expect(screen.getByText("Nothing yet").className).toContain("course-empty-title");
      expect(document.querySelector(".course-empty")?.hasAttribute("data-shared-border-frame")).toBe(true);
      expect(screen.getByText("Come back later.")).not.toBeNull();
      expect(screen.getByRole("button", { name: "Start" })).not.toBeNull();
    });
  });

  describe("buttons", () => {
    it("is the framework's button cell and carries its variant for the stylesheet and the autofocus mark", () => {
      render(<BodyButton icon="check" variant="danger-fill" autofocus onClick={() => undefined}>Delete</BodyButton>);
      const button = screen.getByRole("button", { name: "Delete" });
      expect([button.getAttribute("data-slot"), button.getAttribute("data-variant"), button.hasAttribute("data-autofocus")]).toEqual(["button-group-item", "danger-fill", true]);
      expect(button.closest("[data-slot=button-group]")?.hasAttribute("data-shared-border-cell")).toBe(true);
    });
  });

  describe("dialog", () => {
    it("is a labelled dialog with the close button, the actions in order, Escape and the focus on its autofocus control", () => {
      const escape = vi.fn();
      render(
        <div className="course-app" lang="en">
          <Dialog id="d" role="alertdialog" icon="!" title="Discard?" describedBy="d-text" onEscape={escape} closeLabel="Close" footerLeft={<BodyButton icon="x" autofocus onClick={escape}>Keep</BodyButton>} footerRight={<BodyButton icon="check" primary onClick={() => undefined}>Discard</BodyButton>}>
            <p id="d-text">It cannot be undone.</p>
          </Dialog>
        </div>,
      );
      const dialog = screen.getByRole("alertdialog", { name: "Discard?" });
      expect(dialog.getAttribute("aria-modal")).toBe("true");
      expect(dialog.getAttribute("aria-describedby")).toBe("d-text");
      expect(within(dialog).getAllByRole("button").map((button) => button.getAttribute("aria-label") ?? button.textContent?.trim())).toEqual(["Close", "Keep", "Discard"]);
      expect(document.activeElement).toBe(within(dialog).getByRole("button", { name: "Keep" }));
      fireEvent.keyDown(document, { key: "Escape" });
      expect(escape).toHaveBeenCalled();
    });
  });

  describe("stylesheet", () => {
    it("has no radius, shadow, gap, blur, overflow or colour literal: the idiom's shapes are the framework's", () => {
      const css = controlsCss.replaceAll(/\/\*[\s\S]*?\*\//gu, "");
      expect(css.match(/border-radius|box-shadow|text-shadow|drop-shadow|backdrop-filter|\bgap\s*:|overflow(?:-[xy])?\s*:\s*(?:auto|scroll)|--course-(?:radius|shadow)|#[0-9a-f]{3,8}\b|rgba?\(/giu) ?? []).toEqual([]);
    });

    it("tints a chosen cell with the accent at 10 % instead of filling it", () => {
      const all = rules(controlsCss);
      const chosen = all.find((rule) => rule.selector.includes('[data-state="on"]') && rule.selector.includes('[data-slot="radio"]'));
      expect(chosen?.body).toContain("color-mix(in srgb, var(--active-base) 10%, transparent)");
    });
  });

  describe("contrast of the parts", () => {
    for (const scheme of ["light", "dark"] as const)
      for (const entry of cases.contrast)
        it(`${entry.name} in ${scheme} reaches ${entry.minimum}:1, by hand and by colord`, () => {
          const foreground = colors[entry.foreground]![scheme];
          const background = colors[entry.background]![scheme];
          const own = ratio(foreground, background);
          expect(own).toBeGreaterThanOrEqual(entry.minimum);
          expect(colord(foreground).contrast(background)).toBeCloseTo(own, 1);
        });
  });

  describe("settings page", () => {
    for (const locale of ["de", "en"] as const)
      it(`is four groups in reading order in ${locale}, every yes-or-no a toggle cell with its word and the others' answers radio cells`, () => {
        const text = courseText(locale);
        render(<PreferencesPanel preferences={readPreferences(localStore(memoryStorageOrigin().tab(), "arch"))} locale={locale} text={text} onChange={() => undefined} />);
        expect(screen.getAllByRole("heading", { level: 2 }).map((heading) => heading.textContent)).toEqual(cases.groups[locale]);
        const toggles = document.querySelectorAll('[data-slot="toggle-group-item"][aria-pressed]:not([role="radio"])');
        expect(toggles.length).toBeGreaterThanOrEqual(3);
        for (const toggle of document.querySelectorAll("[data-slot=toggle-state]")) expect(toggle.textContent).toMatch(locale === "de" ? /^(An|Aus)$/u : /^(On|Off)$/u);
        expect(within(screen.getByRole("radiogroup", { name: text("course.preferences.others") })).getAllByRole("radio")).toHaveLength(3);
        expect(document.querySelectorAll(".course-group")).toHaveLength(4);
        expect(document.querySelector("[data-border-radius], [style*='border-radius']")).toBeNull();
      });

    it("explains in its second line why a toggle cannot be turned", () => {
      const text = courseText("en");
      render(<PreferencesPanel preferences={{ ...readPreferences(localStore(memoryStorageOrigin().tab(), "arch")), pets: "off" }} locale="en" text={text} onChange={() => undefined} />);
      const play = document.querySelector('[data-pets-allow="play"]') as HTMLButtonElement;
      expect(play.disabled).toBe(true);
      expect(document.getElementById(play.getAttribute("aria-describedby")!)?.textContent).toBe(text("course.preferences.petsResting"));
    });
  });
});

describe("🎚️ a dialog holds the page's scroll", () => {
  it("puts back only what was scrolled, reading no other element on every scroll", () => {
    const rendered = render(
      <div className="course-app">
        <div data-testid="page" />
        <div data-testid="other" />
        <Dialog id="held" role="dialog" icon={null} title="Held" describedBy="held-body" onEscape={() => undefined}>
          <p id="held-body">Body</p>
        </Dialog>
      </div>,
    );
    const page = screen.getByTestId("page");
    const read = vi.fn(() => 0);
    Object.defineProperty(screen.getByTestId("other"), "scrollTop", { configurable: true, get: read, set: () => undefined });
    read.mockClear();
    page.scrollTop = 40;
    fireEvent.scroll(page);
    expect(page.scrollTop).toBe(0);
    fireEvent.scroll(screen.getByRole("dialog"));
    expect(read).not.toHaveBeenCalled();
    rendered.unmount();
  });
});
