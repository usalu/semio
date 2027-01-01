import { cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { PluginRecoveryPanel, ShellRouteNotFoundPage } from "../../🟦️.tsx";
import { BrowserSaveStateV1 } from "../../../📚️DocumentLibrary/💾️save-state/🟦️.tsx";
import { StuckProgramPanelV1 } from "../../../📚️DocumentLibrary/🪤️stuck-program/🟦️.tsx";
import { syncShellLabelLocale } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import cases from "../🧫️fixtures/recovery.json";

afterEach(cleanup);

it.each(cases)("groups recovery actions with their messages in $locale", async ({ locale, save, recovery, route }) => {
  if (locale !== "en" && locale !== "de") throw new Error(locale);
  syncShellLabelLocale(locale);
  const calls: string[] = [];
  const action = (id: string) => () => { calls.push(id); };
  const view = render(<BrowserSaveStateV1 locale={locale} handover="lost" onTakeOver={action("take")} onSaveFile={action("save")} onOpenCopy={action("copy")} />);
  const verify = async (expected: string[]) => {
    const buttons = Array.from(view.container.querySelectorAll("button"));
    const frame = view.container.querySelector("[data-shared-border-frame]");
    expect(frame).toBeTruthy();
    for (const button of buttons) {
      expect(frame!.contains(button)).toBe(true);
      await waitFor(() => expect(button.disabled).toBe(false));
      fireEvent.click(button);
    }
    expect(calls.splice(0)).toEqual(expected);
  };
  expect(view.getByRole("status").getAttribute("data-shared-border-scroll")).toBe("horizontal");
  await verify(save);
  view.rerender(<PluginRecoveryPanel pluginId="drawing" quarantined onRestart={action("restart")} onDisable={action("disable")} />);
  expect(view.getByRole("alert").closest("[data-shared-border-frame]")).toBeTruthy();
  await verify(recovery);
  view.rerender(<ShellRouteNotFoundPage path="/missing" onHome={action("home")} />);
  await verify(route);
  view.rerender(<StuckProgramPanelV1 locale={locale} unsaved onGoOn={action("reload")} />);
  expect(document.activeElement).toBe(view.getByRole("button"));
  await verify(["reload"]);
});
