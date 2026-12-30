/** 🚨️ What the boot screen says when the application cannot start: the message, the code to copy and the ways on. */
import { bootButtonStyle, bootPanelStyle, bootRowStyle } from "../📐️layout/🟦️.ts";
import { BOOT_WITHOUT_SAVED_KEY } from "../../../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import { TIMEOUT_CODE, bootFailureCodeV1 } from "../⏳️usable/🟦️.ts";

export type BootFailureTextKey = "failed" | "slow" | "retry" | "without" | "kept" | "code" | "copy" | "copied" | "manualCopy" | "withoutBlocked";

export interface BootFailureHostV1 {
  readonly text: (key: BootFailureTextKey) => string;
  /** 💾️ Whether this browser holds a saved document of the application. */
  readonly saved: boolean;
  readonly reload: () => void;
  readonly storage: Pick<Storage, "setItem">;
  readonly copy: (value: string) => Promise<void>;
}

/** 🖼️ Replaces the progress of `view` by the failure; starting without the saved document only skips it once and deletes nothing. */
export function showBootFailureV1(view: HTMLElement, error: unknown, host: BootFailureHostV1): void {
  const document = view.ownerDocument;
  view.style.cssText = bootPanelStyle;
  const reported = (error as { code?: unknown } | null)?.code;
  const code = typeof reported === "string" ? reported : bootFailureCodeV1(String((error as Error | null)?.message ?? error));
  const line = (tag: "p" | "code", content: string): HTMLElement => {
    const element = document.createElement(tag);
    element.textContent = content;
    element.style.cssText = bootRowStyle;
    return element;
  };
  const button = (label: string, run: (element: HTMLButtonElement) => void): HTMLButtonElement => {
    const element = document.createElement("button");
    element.type = "button";
    element.textContent = label;
    element.style.cssText = bootButtonStyle;
    element.onclick = () => run(element);
    return element;
  };
  const shown = line("code", code);
  shown.style.userSelect = "all";
  const status = line("p", "");
  status.setAttribute("role", "status");
  status.hidden = true;
  const announce = (text: string) => {
    status.hidden = !text;
    status.textContent = text;
  };
  const retry = button(host.text("retry"), () => host.reload());
  view.setAttribute("role", "alert");
  view.replaceChildren(line("p", host.text(code === TIMEOUT_CODE ? "slow" : "failed")), retry);
  if (host.saved) {
    const without = button(host.text("without"), () => {
      try {
        host.storage.setItem(BOOT_WITHOUT_SAVED_KEY, "1");
      } catch {
        announce(host.text("withoutBlocked"));
        return;
      }
      host.reload();
    });
    view.append(without, line("p", host.text("kept")));
  }
  view.append(line("p", host.text("code")), shown, button(host.text("copy"), async (element) => {
    try {
      await host.copy(code);
      element.textContent = host.text("copied");
      announce("");
    } catch {
      element.textContent = host.text("copy");
      announce(host.text("manualCopy"));
    }
  }), status);
  retry.focus();
}
