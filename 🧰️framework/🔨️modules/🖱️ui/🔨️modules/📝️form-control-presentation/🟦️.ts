// #region 🧲️Header
// 💻️ framework/ui/modules/📝️form-control-presentation/component.ts
// 2026 Ueli Saluz <ueli@semio-tech.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import { cn } from "../🏷️class-name-composition/🟦️.ts";
import { interactiveControlTransitionClass } from "../🖱️interaction-presentation/🟦️.ts";
// #endregion 🔌️Adapters

// #region 🧾️FormControlPresentation
/** 🎯️ Native focus affordances removed from form controls; focus, open and invalid lines belong to the border compositor. */
export const formControlResetClass = cn("outline-none focus-visible:ring-0 shadow-none", interactiveControlTransitionClass);

/** 🚫️ Native browser affordances disabled on editable UI controls. */
export const uiFormControlBrowserDefaultProps = {
  autoComplete: "off",
  autoCorrect: "off",
  autoCapitalize: "off",
  spellCheck: false,
  "data-1p-ignore": true,
  "data-lpignore": "true",
} as const;

/** 🪪️ Whether an `autocomplete` value names an autofill token rather than leaving assistance off. */
function isAutofillToken(autoComplete: string | null | undefined): boolean {
  return !!autoComplete && autoComplete !== "off";
}

/** 🪪️ {@link uiFormControlBrowserDefaultProps}, or for a control that carries an autofill token, the same without the opt-outs of autofill and password managers.
 * @see {@link https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#autofill | HTML autofill tokens} */
export function uiFormControlBrowserProps(autoComplete: string | undefined) {
  const { autoComplete: off, "data-1p-ignore": onePassword, "data-lpignore": lastPass, ...rest } = uiFormControlBrowserDefaultProps;
  return isAutofillToken(autoComplete) ? { ...rest, autoComplete } : uiFormControlBrowserDefaultProps;
}
// #endregion 🧾️FormControlPresentation

/** 🧹️ Applies {@link uiFormControlBrowserDefaultProps} to a live form control (idempotent). */
export function applyUiFormControlBrowserDefaults(element: HTMLInputElement | HTMLTextAreaElement): void {
  if (element.dataset.uiBrowserDefaults === "true") return;
  const kind = element instanceof HTMLInputElement ? (element.type || "text").toLowerCase() : "textarea";
  if (kind === "file" || kind === "checkbox" || kind === "radio" || kind === "hidden" || kind === "range" || kind === "color") return;
  const autofill = isAutofillToken(element.getAttribute("autocomplete"));
  if (!autofill) element.setAttribute("autocomplete", "off");
  element.spellcheck = false;
  element.autocapitalize = "off";
  element.setAttribute("autocorrect", "off");
  if (!autofill) {
    element.setAttribute("data-1p-ignore", "");
    element.setAttribute("data-lpignore", "true");
  }
  element.dataset.uiBrowserDefaults = "true";
}
