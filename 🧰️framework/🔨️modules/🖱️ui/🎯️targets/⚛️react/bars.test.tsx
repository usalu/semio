import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { TutorialBar } from "./🎥️tutorial-ui/🟦️.tsx";
import { DesktopTitlebar } from "./🖥️fullscreen/🟦️.tsx";
import cases from "./bars.json";

afterEach(cleanup);

it("keeps all desktop commands in one non-draggable group above the title bar edge", () => {
  const calls: string[] = [];
  const controls = { minimize: () => calls.push("minimize"), maximize: () => calls.push("maximize"), close: () => calls.push("close") };
  const { container } = render(<DesktopTitlebar title="Fenster" controls={controls} />);
  const row = container.querySelector('[data-slot="desktop-window-controls"]')!;
  for (const button of row.querySelectorAll("button")) {
    expect(button.getAttribute("aria-label")).toBeTruthy();
    fireEvent.click(button);
  }
  expect(calls).toEqual(cases.window);
  expect(row.getAttribute("data-shared-border-edges")).toBe("left");
});

it("keeps tutorial controls and recording feedback inside the same scrolling strip", () => {
  const calls: string[] = [];
  const run = (name: string) => () => calls.push(name);
  const seek = vi.fn();
  const { container } = render(<TutorialBar title="Kapitel" durationMs={10000} playing={false} rate={1} muted={false} captionsOn recording recordAvailable
    clock={{ subscribe: () => () => {}, getTimeMs: () => 0 }} chapters={[{ id: "two", title: "Zwei", atMs: 2000 }]}
    onPlayPause={run("play")} onStop={run("stop")} onRateChange={run("rate")} onMutedChange={run("mute")} onCaptionsChange={run("captions")}
    onRecordToggle={run("record")} onAddChapter={run("addChapter")} onSeek={seek} />);
  const row = container.querySelector('[data-shared-border-scroll="horizontal"]')!;
  for (const id of cases.tutorial) fireEvent.click(row.querySelector(`[id="ui.tutorial.${id}"]`)!);
  expect(calls).toEqual(cases.tutorial);
  fireEvent.click(row.querySelector('[data-slot="tutorial-chapter-tick"]')!);
  expect(seek).toHaveBeenCalledWith(2000);
  expect(row.querySelector('[data-slot="tutorial-recording-indicator"]')).toBeTruthy();
  expect(container.querySelector("nav")?.classList.contains("border-t")).toBe(false);
});
