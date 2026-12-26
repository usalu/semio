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

it("gives the first field the focus only when nothing holds it", async () => {
  const root = document.body.appendChild(document.createElement("div"));
  root.innerHTML = '<input id="command-app.energy.draw.arg.name.input"><button id="other">x</button><button id="command-app.energy.draw-execute">Execute</button>';
  root.querySelector<HTMLElement>("[id$=execute]")!.scrollIntoView = () => {};
  revealCommandFormV1(root);
  await frame();
  await frame();
  expect(document.activeElement).toBe(root.querySelector("input"));
  root.querySelector<HTMLElement>("#other")!.focus();
  revealCommandFormV1(root);
  await frame();
  await frame();
  expect(document.activeElement?.id).toBe("other");
  root.remove();
});
