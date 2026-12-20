import * as React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Radio, RadioGroup } from "./🧱️elements/🔘️Radio/🟦️.tsx";

afterEach(cleanup);

const cssEscape = (value: string): string => value.replace(/[^\w-]/gu, character => `\\${character}`);
Object.assign((globalThis.CSS ??= {} as typeof CSS), { escape: (globalThis.CSS as { escape?: typeof cssEscape }).escape ?? cssEscape });
Object.assign((window.CSS ??= {} as typeof CSS), { escape: (globalThis.CSS as { escape?: typeof cssEscape }).escape });

interface Sequence { readonly name: string; readonly values: string[]; readonly disabled: string[]; readonly initial: string | null; readonly keys: string; readonly expected: string }
const { sequences } = JSON.parse(readFileSync(resolve(import.meta.dirname, "keyboard.cases.json"), "utf8")) as { sequences: Sequence[] };

const checkedOf = (container: HTMLElement) => container.querySelector<HTMLInputElement>("input[type=radio]:checked")?.value;

describe("radio keyboard model against user-event's native radio behaviour", () => {
  for (const entry of sequences) it(entry.name, async () => {
    const user = userEvent.setup();
    const ours = render(
      <RadioGroup aria-label="ours" defaultValue={entry.initial ?? undefined}>
        {entry.values.map(value => <Radio key={value} value={value} label={value} disabled={entry.disabled.includes(value)} />)}
      </RadioGroup>,
    );
    const ourInitial = ours.container.querySelector<HTMLInputElement>(`input[value="${entry.initial}"]`)!;
    ourInitial.focus();
    await user.keyboard(entry.keys);
    const ourResult = checkedOf(ours.container);
    cleanup();
    const native = render(
      <div role="radiogroup" aria-label="native">
        {entry.values.map(value => <input key={value} type="radio" name="n" value={value} disabled={entry.disabled.includes(value)} defaultChecked={value === entry.initial} />)}
      </div>,
    );
    native.container.querySelector<HTMLInputElement>(`input[value="${entry.initial}"]`)!.focus();
    await user.keyboard(entry.keys);
    expect(ourResult).toBe(entry.expected);
    expect(checkedOf(native.container)).toBe(entry.expected);
  });
});
