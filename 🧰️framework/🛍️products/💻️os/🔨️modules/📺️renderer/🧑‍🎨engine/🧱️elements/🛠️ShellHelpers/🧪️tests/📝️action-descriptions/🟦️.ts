// #region 🧲️Header
/** 📝️ A declared action description reaches every surface that offers the action: the palette row and the Actions rail row carry it in the active language and terminology, and a row without one stays plain text. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { describe, expect, it } from "vitest";
import { actionDescriptionText } from "../../🏷️labels/🟦️.tsx";
import { actionRowLabel } from "../../🪟️window-panes/🟦️.tsx";
// #endregion 🔌️Adapters

//#region 🧱️Fixtures
const described = { semantics: { description: { native: { en: "Adds every kind.", de: "Fügt alle Arten hinzu." }, reuse: { en: "Adds every item.", de: "Fügt alle Posten hinzu." } } } };
//#endregion 🧱️Fixtures

describe("actionDescriptionText", () => {
  it("answers the declared description per language and terminology", () => {
    expect(actionDescriptionText(described, "native", "en")).toBe("Adds every kind.");
    expect(actionDescriptionText(described, "native", "de")).toBe("Fügt alle Arten hinzu.");
    expect(actionDescriptionText(described, "reuse", "de")).toBe("Fügt alle Posten hinzu.");
  });
  it("omits missing descriptions and shows available languages for unsupported locales", () => {
    expect(actionDescriptionText({ semantics: {} }, "native", "en")).toBeUndefined();
    expect(actionDescriptionText({}, "native", "en")).toBeUndefined();
    expect(actionDescriptionText(described, "native", "fr")).toBe("Adds every kind. | Fügt alle Arten hinzu.");
  });
});

describe("actionRowLabel", () => {
  it("keeps plain text without a description", () => {
    expect(actionRowLabel("Copy", undefined)).toBe("Copy");
  });
  it("carries the description as tooltip and accessible description", () => {
    const label = actionRowLabel("Stock From Catalogue", "Adds every kind.") as { props: Record<string, unknown> };
    expect(label.props).toMatchObject({ title: "Adds every kind.", "aria-description": "Adds every kind.", children: "Stock From Catalogue" });
  });
});
