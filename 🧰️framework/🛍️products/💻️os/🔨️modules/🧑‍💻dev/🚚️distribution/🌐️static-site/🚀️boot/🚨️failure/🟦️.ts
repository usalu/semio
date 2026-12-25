/** 🚨️ What the boot screen says when the application cannot start: the message, the code to copy and the ways on. */
import { BOOT_WITHOUT_SAVED_KEY } from "../../../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import { TIMEOUT_CODE, bootFailureCodeV1 } from "../⏳️usable/🟦️.ts";

export type BootFailureTextKey = "failed" | "slow" | "retry" | "without" | "kept" | "code" | "copy" | "copied";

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
  const reported = (error as { code?: unknown } | null)?.code;
  const code = typeof reported === "string" ? reported : bootFailureCodeV1(String((error as Error | null)?.message ?? error));
  const line = (tag: "p" | "code", content: string): HTMLElement => {
    const element = document.createElement(tag);
    element.textContent = content;
    element.style.cssText = "margin:0;max-width:32rem";
    return element;
  };
  const button = (label: string, run: (element: HTMLButtonElement) => void): HTMLButtonElement => {
    const element = document.createElement("button");
    element.type = "button";
    element.textContent = label;
    element.style.cssText = "font:inherit;padding:8px 16px;min-height:44px";
    element.onclick = () => run(element);
    return element;
  };
  const shown = line("code", code);
  shown.style.userSelect = "all";
  const retry = button(host.text("retry"), () => host.reload());
  view.setAttribute("role", "alert");
  view.replaceChildren(line("p", host.text(code === TIMEOUT_CODE ? "slow" : "failed")), retry);
  if (host.saved) {
    const without = button(host.text("without"), () => {
      host.storage.setItem(BOOT_WITHOUT_SAVED_KEY, "1");
      host.reload();
    });
    view.append(without, line("p", host.text("kept")));
  }
  view.append(line("p", host.text("code")), shown, button(host.text("copy"), (element) => void host.copy(code).then(() => { element.textContent = host.text("copied"); }, () => undefined)));
  retry.focus();
}
