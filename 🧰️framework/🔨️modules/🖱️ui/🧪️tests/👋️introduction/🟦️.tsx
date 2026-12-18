import { readFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { describe, expect, it, vi } from "vitest";
import * as React from "react";
import { fireEvent, render } from "@testing-library/react";
import { type IntroductionDefinition } from "@semio-tech/framework-onboarding/declaration";
import { initUiLocaleSync } from "@semio-tech/ui-react/i18n";
import { registerIntroductionSurfaceResolver as publicRegisterIntroductionSurfaceResolver } from "../../🎯️targets/⚛️react/📦️packages/🟦️typescript/👋️introduction.ts";
import { Vector2 } from "three";
import fixture from "../🧫️fixtures/👋️introduction/🔣️.json";
import { UIIntroduction, ndcToViewportPoint, registerIntroductionSurfaceResolver, resolveIntroductionPoint, splitIntroductionBodyParagraphs } from "@semio-tech/ui-react/introduction";

describe("independent introduction contract", () => {
  it("keeps its complete UI source graph independent of scene, diagram and reference renderers", () => {
    const uiRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
    const seen = new Set<string>();
    const visit = (path: string): void => {
      if (seen.has(path)) return;
      seen.add(path);
      expect(path).not.toBe(resolve(uiRoot, "🎯️targets/⚛️react/🟦️.tsx"));
      expect(path).not.toBe(resolve(uiRoot, "🧱️elements/🔌️Ports/🟦️.tsx"));
      const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
      const specifiers: string[] = [];
      const dynamicImports = (node: ts.Node): void => {
        if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteral(node.arguments[0])) specifiers.push(node.arguments[0].text);
        ts.forEachChild(node, dynamicImports);
      };
      dynamicImports(source);
      for (const statement of source.statements) {
        if (!ts.isImportDeclaration(statement) && !ts.isExportDeclaration(statement)) continue;
        if (!statement.moduleSpecifier || !ts.isStringLiteral(statement.moduleSpecifier)) continue;
        if (ts.isImportDeclaration(statement) && statement.importClause?.isTypeOnly) continue;
        const bindings = ts.isImportDeclaration(statement) ? statement.importClause?.namedBindings : statement.exportClause;
        if (bindings && (ts.isNamedImports(bindings) || ts.isNamedExports(bindings)) && bindings.elements.every(binding => binding.isTypeOnly)) continue;
        if (ts.isExportDeclaration(statement) && statement.isTypeOnly) continue;
        specifiers.push(statement.moduleSpecifier.text);
      }
      for (const specifier of specifiers) {
        expect(specifier).not.toMatch(/^(?:@semio-tech\/ui-react$|three(?:\/|$)|@react-three\/|@xyflow\/|pdfjs-dist(?:\/|$))/);
        if (!specifier.startsWith(".")) continue;
        const target = resolve(dirname(path), specifier);
        const resolved = [target, `${target}.ts`, `${target}.tsx`].find(candidate => existsSync(candidate));
        expect(resolved, `${path}: ${specifier}`).toBeDefined();
        if (resolved) visit(resolved);
      }
    };
    visit(resolve(uiRoot, "🎯️targets/⚛️react/👋️introduction/🟦️.tsx"));
    expect(seen.size).toBeGreaterThan(1);
  });

  it.each(["en", "de"] as const)("renders and completes the tour using %s chrome independently", (locale) => {
    initUiLocaleSync(locale);
    const onDismiss = vi.fn();
    const { container } = render(<UIIntroduction introduction={fixture.introduction as IntroductionDefinition} stepIndex={0} onStepIndexChange={vi.fn()} onDismiss={onDismiss} />);
    expect(container.querySelectorAll('[data-slot="introduction-body-paragraph"]')).toHaveLength(fixture.paragraphs.expected.length);
    const next = container.querySelector<HTMLButtonElement>('[id="ui.introduction.next"]');
    expect(next).not.toBeNull();
    expect(next?.textContent).toContain(fixture.chrome[locale].done);
    fireEvent.click(next!);
    expect(onDismiss).toHaveBeenCalledWith(true);
  });

  it("does not survey the page beneath it again when only its own surface activates", async () => {
    initUiLocaleSync("en");
    const frames = [0, 1, 2].map(() => Object.assign(document.body.appendChild(document.createElement("div")), { hidden: false }));
    frames.forEach((frame, index) => frame.setAttribute("data-slot", `demonstrator-pane-card-${index}`));
    const stacks: string[] = [];
    const surveyed = () => (stacks.push(new Error().stack ?? ""), { left: 0, top: 0, right: 10, bottom: 10, width: 10, height: 10, x: 0, y: 0, toJSON: () => ({}) }) as DOMRect;
    frames.forEach(frame => { frame.getBoundingClientRect = surveyed; });
    const { container } = render(<UIIntroduction introduction={fixture.introduction as IntroductionDefinition} stepIndex={0} onStepIndexChange={vi.fn()} onDismiss={vi.fn()} />);
    const box = container.ownerDocument.querySelector<HTMLElement>('[data-slot="introduction-info-box"]')!;
    const press = async (): Promise<void> => {
      fireEvent.pointerDown(box.querySelector('[data-slot="introduction-body"]') ?? box);
      await new Promise(settle => setTimeout(settle, 50));
    };
    await press();
    stacks.length = 0;
    await press();
    expect(stacks).toHaveLength(0);
    frames.forEach(frame => frame.remove());
  });

  it("projects shared fixtures with the independent Three vector oracle", () => {
    for (const { ndc, expected } of fixture.projection) {
      const { left, top, width, height } = fixture.viewport;
      const oracle = new Vector2(ndc.x, -ndc.y).addScalar(1).multiply(new Vector2(width / 2, height / 2)).add(new Vector2(left, top));
      expect(ndcToViewportPoint(ndc, fixture.viewport)).toEqual(expected);
      expect({ x: oracle.x, y: oracle.y }).toEqual(expected);
    }
  });

  it("resolves scene coordinates through the shared registry without a scene runtime", () => {
    expect(publicRegisterIntroductionSurfaceResolver).toBe(registerIntroductionSurfaceResolver);
    const dispose = publicRegisterIntroductionSurfaceResolver(fixture.surface.windowId, {
      scenePoint: () => ({ ...fixture.surface.expected, visible: true }),
    });
    try {
      expect(resolveIntroductionPoint({ kind: "scene", id: fixture.surface.windowId, position: fixture.surface.worldPoint as [number, number, number] })).toEqual(fixture.surface.expected);
    } finally {
      dispose();
    }
    expect(resolveIntroductionPoint({ kind: "scene", id: fixture.surface.windowId, position: fixture.surface.worldPoint as [number, number, number] })).toBeNull();
  });

  it("retains paragraph layout from the language neutral fixture", () => {
    expect(splitIntroductionBodyParagraphs(fixture.paragraphs.input)).toEqual(fixture.paragraphs.expected);
  });

  it("presents the coachmark as a titled dialog with progress, never dismisses on a veil click, skips on Escape and leaves the shared chrome untouched", () => {
    initUiLocaleSync("en");
    const onDismiss = vi.fn();
    const onStep = vi.fn();
    const steps = (fixture.introduction as IntroductionDefinition).steps.length;
    const { container, rerender } = render(<UIIntroduction presentation="coachmark" coachmark={{ formatProgress: (current, total) => `step ${current} of ${total}` }} introduction={fixture.introduction as IntroductionDefinition} stepIndex={0} onStepIndexChange={onStep} onDismiss={onDismiss} />);
    const box = document.querySelector<HTMLElement>('[data-slot="introduction-coachmark"]')!;
    expect(box.getAttribute("role")).toBe("dialog");
    expect(document.querySelector('[data-slot="introduction-info-box"]')).toBeNull();
    expect(box.querySelector('[data-slot="introduction-progress"]')?.textContent).toBe(`step 1 of ${steps}`);
    expect(box.querySelectorAll('[data-slot="introduction-body-paragraph"]')).toHaveLength(fixture.paragraphs.expected.length);
    expect(document.activeElement).toBe(box.querySelector('[data-slot="introduction-info-box-title"]'));
    fireEvent.pointerDown(document.querySelector(".ui-veil")!);
    fireEvent.click(document.querySelector(".ui-veil")!);
    expect(onDismiss).not.toHaveBeenCalled();
    fireEvent.click(box.querySelector('button[data-kind="primary"]')!);
    expect(onDismiss).toHaveBeenLastCalledWith(true);
    fireEvent.keyDown(document, { key: "Escape" });
    expect(onDismiss).toHaveBeenLastCalledWith(false);
    expect(onStep).not.toHaveBeenCalled();
    rerender(<UIIntroduction introduction={fixture.introduction as IntroductionDefinition} stepIndex={0} onStepIndexChange={vi.fn()} onDismiss={vi.fn()} />);
    expect(container.ownerDocument.querySelector('[data-slot="introduction-coachmark"]')).toBeNull();
    expect(container.ownerDocument.querySelector('[data-slot="introduction-info-box"]')).not.toBeNull();
  });

  it("renders the logos of a step in the title row before its heading and the progress with the dots in one cell", () => {
    initUiLocaleSync("en");
    const base = fixture.introduction as IntroductionDefinition;
    const withLogos = { ...base, steps: base.steps.map((step, index) => (index === 0 ? { ...step, logos: [{ src: "data:image/gif;base64,R0lGODlhAQABAAAAACw=", alt: "Logo" }] } : step)) } as IntroductionDefinition;
    render(<UIIntroduction presentation="coachmark" introduction={withLogos} stepIndex={0} onStepIndexChange={vi.fn()} onDismiss={vi.fn()} />);
    const head = document.querySelector('[data-slot="introduction-coachmark-head"]')!;
    const logos = head.querySelector('[data-slot="introduction-coachmark-logos"]')!;
    expect(logos.querySelector("img")?.getAttribute("alt")).toBe("Logo");
    expect(logos.compareDocumentPosition(head.querySelector("h2")!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(document.querySelector('[data-slot="introduction-coachmark-body"] [data-slot="introduction-coachmark-logos"]')).toBeNull();
    const chip = document.querySelector('[data-slot="introduction-step-chip"]')!;
    expect(chip.querySelector('[data-slot="introduction-progress"]')).not.toBeNull();
    expect(chip.querySelector('[data-slot="introduction-dots"]')).not.toBeNull();
  });
});
