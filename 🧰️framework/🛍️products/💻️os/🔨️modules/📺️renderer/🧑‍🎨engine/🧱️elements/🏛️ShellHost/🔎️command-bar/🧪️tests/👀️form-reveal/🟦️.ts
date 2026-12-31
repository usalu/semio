/** 👀️ The form of an opened command is scrolled into view once it is there, and not after the command was closed again. */
import { expect, it, vi } from "vitest";
import { revealCommandFormV1 } from "../../👀️form-reveal/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));

it("waits for the form, shows its Execute button and stops when the command closes", async () => {
  const root = document.createElement("div");
  const shown = vi.fn();
  revealCommandFormV1(root, "app:bim:createEntity");
  await frame();
  const execute = root.appendChild(document.createElement("button"));
  execute.id = "command-app.bim.createEntity-execute";
  execute.scrollIntoView = shown;
  await frame();
  await frame();
  expect(shown).toHaveBeenCalledExactlyOnceWith({ block: "nearest" });
  revealCommandFormV1(root, "app:bim:createEntity")();
  await frame();
  await frame();
  expect(shown).toHaveBeenCalledOnce();
});

it("gives the first field the focus only when nothing holds it", async () => {
  const root = document.body.appendChild(document.createElement("div"));
  root.innerHTML = '<input id="command.app.energy.draw.arg.name.input"><button id="other">x</button><button id="command-app.energy.draw-execute">Execute</button>';
  root.querySelector<HTMLElement>("[id$=execute]")!.scrollIntoView = () => {};
  revealCommandFormV1(root, "app:energy:draw");
  await frame();
  await frame();
  expect(document.activeElement).toBe(root.querySelector("input"));
  root.querySelector<HTMLElement>("#other")!.focus();
  revealCommandFormV1(root, "app:energy:draw");
  await frame();
  await frame();
  expect(document.activeElement?.id).toBe("other");
  root.remove();
});

it("waits for the exact command in its own shell while other forms exist", async () => {
  const shells = document.body.appendChild(document.createElement("div"));
  try {
    const roots = new Map<string, HTMLElement>();
    const revealed = vi.fn();
    const [foreign, stale, requested] = fixture.forms;
    const mountForm = (form: (typeof fixture.forms)[number]) => {
      let root = roots.get(form.shell);
      if (!root) {
        root = shells.appendChild(document.createElement("div"));
        root.dataset.shellId = form.shell;
        roots.set(form.shell, root);
      }
      for (const [top, name] of form.fields.entries()) {
        const input = root.appendChild(document.createElement("input"));
        input.id = `command.${form.element}.arg.${name}.input`;
        vi.spyOn(input, "getBoundingClientRect").mockImplementation(() => new DOMRect(0, top, 1, 1));
      }
      const execute = root.appendChild(document.createElement("button"));
      execute.id = `command-${form.element}-execute`;
      execute.scrollIntoView = () => revealed(form.shell, form.element);
      return root;
    };
    const root = mountForm(stale!);
    const child = mountForm(foreign!);
    root.prepend(child);
    revealCommandFormV1(root, fixture.command);
    await frame();
    expect(revealed).not.toHaveBeenCalled();
    mountForm(requested!);
    await frame();
    await frame();
    expect(revealed).toHaveBeenCalledExactlyOnceWith(fixture.shell, requested!.element);
    expect(document.activeElement).toBe([...root.querySelectorAll(`[id="${fixture.focus}"]`)].find(field => field.closest("[data-shell-id]") === root));
  } finally { shells.remove(); }
});
