/** ✏️ Text peer carets (collab STEP 14, writer): from the shared `✏️text-carets` fixture, `TextPeerCaretsOverlayV1`
 * paints exactly one caret per OTHER actor that published a `space: "text"` view of this window, at its WORLD caret projected
 * through the viewer's own camera, with the localized accessible name (en + de); its own caret, another window and a
 * canvas-space view paint nothing. */
import { afterEach, describe, expect, it } from "vitest";
import { createElement } from "react";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react/source";
import { cleanup, render } from "@semio-tech/ui-react/test";
import { TextPeerCaretsOverlayV1 } from "../../🟦️.tsx";
import { clearArtifactPresenceRosterV1, publishArtifactPresenceRosterV1, publishLocalPresenceActorV1 } from "../../🟦️.ts";
import fixture from "../🧫️fixtures/✏️text-carets/🔣️.json" with { type: "json" };
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
const owners = new LocalDocumentOwnerRegistryV1();
const owner = owners.acquire({ pluginId: "writer", appId: "writer", sessionInstanceId: 1, runtimeKey: "local", clientInstanceId: "text-presence" });

afterEach(() => {
  cleanup();
  clearArtifactPresenceRosterV1("local");
});

describe("TextPeerCaretsOverlayV1", () => {
  for (const locale of ["en", "de"] as const) {
    it(`paints every other actor's caret at its projected text position (${locale})`, () => {
      publishLocalPresenceActorV1("local", fixture.myActor);
      publishArtifactPresenceRosterV1("local", fixture.roster as never);
      const view = render(createElement(LocalDocumentOwnerContext.Provider, { value: owner }, createElement(TextPeerCaretsOverlayV1, { windowId: fixture.windowId, project: ([x, y]: readonly [number, number]) => ({ x, y: y - fixture.cameraY }), frame: 0, lineHeightPx: fixture.lineHeightPx, locale })));
      const carets = [...view.container.querySelectorAll<HTMLElement>("[data-peer-caret]")].map((element) => ({
        actor: element.getAttribute("data-peer-actor"),
        x: Number.parseFloat(element.style.left),
        y: Number.parseFloat(element.style.top),
        height: Number.parseFloat(element.style.height),
        label: element.getAttribute("aria-label"),
        cursor: element.hasAttribute("data-peer-cursor"),
      }));
      expect(carets).toEqual(fixture.expected.map((row) => ({ actor: row.actor, x: row.x, y: row.y, height: fixture.lineHeightPx, label: row.label[locale], cursor: true })));
    });
  }

  for (const locale of ["en", "de"] as const) {
    it(`shows every other actor's pending typing run on this window beside its caret (${locale})`, () => {
      publishLocalPresenceActorV1("local", fixture.myActor);
      publishArtifactPresenceRosterV1("local", fixture.roster as never);
      const view = render(createElement(LocalDocumentOwnerContext.Provider, { value: owner }, createElement(TextPeerCaretsOverlayV1, { windowId: fixture.windowId, project: ([x, y]: readonly [number, number]) => ({ x, y: y - fixture.cameraY }), frame: 0, lineHeightPx: fixture.lineHeightPx, locale })));
      const typing = [...view.container.querySelectorAll<HTMLElement>("[data-peer-caret]")].flatMap((caret) => {
        const preview = caret.querySelector<HTMLElement>("[data-peer-typing]");
        return preview === null ? [] : [{ actor: caret.getAttribute("data-peer-actor"), text: preview.textContent, deleted: preview.querySelector("s")?.textContent ?? "", label: preview.getAttribute("aria-label") }];
      });
      expect(typing).toEqual(fixture.expectedTyping.map((row) => ({ actor: row.actor, text: row.text, deleted: row.deleted, label: row.label[locale] })));
    });
  }

  it("names peer carets in the nearest editor language", () => {
    publishLocalPresenceActorV1("local", fixture.myActor);
    publishArtifactPresenceRosterV1("local", fixture.roster as never);
    const locales = ["en", "de"] as const;
    const instances = locales.map(locale => createShellI18nInstance(locale));
    try {
      const view = render(<LocalDocumentOwnerContext.Provider value={owner}>{instances.map((instance, index) =>
        <UiI18nProvider key={index} instance={instance}>
          <TextPeerCaretsOverlayV1 windowId={fixture.windowId} project={([x, y]) => ({ x, y })} frame={0} lineHeightPx={fixture.lineHeightPx} />
        </UiI18nProvider>)}</LocalDocumentOwnerContext.Provider>);
      expect(Array.from(view.container.querySelectorAll("[data-peer-caret]"), caret => caret.getAttribute("aria-label")))
        .toEqual(locales.flatMap(locale => fixture.expected.map(row => row.label[locale])));
    } finally { instances.forEach(instance => disposeShellI18nInstance(instance)); }
  });

  it("paints nothing without a caret projection", () => {
    publishLocalPresenceActorV1("local", fixture.myActor);
    publishArtifactPresenceRosterV1("local", fixture.roster as never);
    const view = render(createElement(LocalDocumentOwnerContext.Provider, { value: owner }, createElement(TextPeerCaretsOverlayV1, { windowId: fixture.windowId, project: () => null, frame: 0, lineHeightPx: fixture.lineHeightPx })));
    expect(view.container.querySelector("[data-peer-caret]")).toBeNull();
  });
});
