/** 👀️ The form of an opened command is scrolled into view once it is there, and not after the command was closed again. */
import { expect, it, vi } from "vitest";
import { revealCommandFormV1 } from "../../👀️form-reveal/🟦️.ts";

const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));

it("waits for the form, shows its Execute button and stops when the command closes", async () => {
  const root = document.createElement("div");
  const shown = vi.fn();
  revealCommandFormV1(root);
  await frame();
  const execute = root.appendChild(document.createElement("button"));
  execute.id = "command-app.bim.createEntity-execute";
  execute.scrollIntoView = shown;
  await frame();
  await frame();
  expect(shown).toHaveBeenCalledExactlyOnceWith({ block: "nearest" });
  revealCommandFormV1(root)();
  await frame();
  await frame();
  expect(shown).toHaveBeenCalledOnce();
});
