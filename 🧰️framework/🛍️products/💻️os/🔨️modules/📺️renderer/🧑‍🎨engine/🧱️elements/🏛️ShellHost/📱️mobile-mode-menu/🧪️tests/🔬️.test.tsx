/** 🧪️ The phone mode menu against its shared cases, queried by accessible role and name. */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, mock } from "bun:test";
import fixture from "../🧫️fixtures/🔣️modes.json";
import { MobileModeMenu } from "../🟦️.tsx";

afterEach(cleanup);

describe("MobileModeMenu", () => {
  for (const entry of fixture.cases) {
    it(entry.name, () => {
      const chosen = mock((_modeId: string) => {});
      const { container } = render(<MobileModeMenu label={entry.label} modes={entry.modes} activeModeId={entry.activeModeId} onModeChange={chosen} />);
      if (entry.modes.length <= 1) {
        expect(container.childElementCount).toBe(0);
        return;
      }
      const trigger = screen.getByRole("combobox", { name: entry.label });
      expect(trigger.style.minBlockSize).toBe("2.75rem");
      expect(trigger.textContent).toContain(entry.modes.find((mode) => mode.id === entry.activeModeId)!.text);
      fireEvent.keyDown(trigger, { key: "ArrowDown" });
      expect(screen.getAllByRole("option").map((option) => option.textContent)).toEqual(entry.modes.map((mode) => mode.text));
      fireEvent.click(screen.getByRole("option", { name: entry.modes.find((mode) => mode.id === entry.choose)!.text }));
      expect(chosen).toHaveBeenCalledWith(entry.choose);
    });
  }
});
