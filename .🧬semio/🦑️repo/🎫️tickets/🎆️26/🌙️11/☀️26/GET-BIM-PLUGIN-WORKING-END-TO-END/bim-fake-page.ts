/** 🎭️ A page that records every input and shows, for every window, a picture of the state the input left: Playwright's shape as far as the driver uses it. */
export function fakePage(shows: { rows?: Record<string, number>; drawing?: () => string; invisible?: RegExp; labels?: { raw: string[]; cut: string[] }; item?: { selected: boolean; inView: boolean }; scroll?: readonly number[]; keyboardWall?: { focusAfter: number; announcement?: string; wallDelta?: number; loseFocusAt?: number; navigateAt?: number; undoNoop?: boolean }; keyboardDimension?: { focusAfter: number; announcement?: string; dimensionDelta?: number; loseFocusAt?: number; navigateAt?: number; undoNoop?: boolean } } = {}) {
  const inputs: string[] = [];
  let listed = 0, asked = 0, tabs = 0, placements = 0, wallDelta = 0, dimensionDelta = 0;
  const keyboard = shows.keyboardWall ?? shows.keyboardDimension;
  let blankDocument = false;
  const locator = (selector: string, matches = () => true): any => ({
    selector,
    first: () => locator(selector, matches),
    nth: (index: number) => locator(`${selector}#${index}`),
    or: (other: any) => locator(`${selector}|${other.selector}`),
    filter: (query?: { hasText?: RegExp | string }) => selector === "role=combobox " && (typeof query?.hasText === "string" ? "Demo House".includes(query.hasText) : query?.hasText?.test("Demo House")) ? locator(selector, () => !blankDocument) : locator(selector, matches),
    locator: (inner: string) => locator(`${selector} ${inner}`),
    getByRole: (role: string, query?: { name?: unknown }) => locator(`${selector} role=${role} ${String(query?.name ?? "")}`),
    count: async () => matches() ? 1 : 0,
    click: async () => {
      inputs.push(`click ${selector}`);
      if (selector === '[id="command-os.os.newDocument-execute"]') blankDocument = true;
    },
    waitFor: async () => undefined,
    scrollIntoViewIfNeeded: async () => undefined,
    isVisible: async () => !shows.invisible?.test(selector),
    isChecked: async () => true,
    innerText: async () => selector.includes("window-tool-announcement") && keyboard ? keyboard.announcement ?? (shows.keyboardDimension ? "Click the points to measure" : "Click the start point") : `1 issues imported, 0 skipped. ${selector}`,
    allInnerTexts: async () => [selector],
    inputValue: async () => "",
    getAttribute: async () => "false",
    boundingBox: async () => ({ x: 0, y: 0, width: 1000, height: 800 }),
    screenshot: async () => Buffer.from(shows.drawing?.() ?? "still"),
    evaluate: async () => { inputs.push("focus-check"); return !!keyboard && tabs >= keyboard.focusAfter && placements !== keyboard.loseFocusAt; },
    evaluateAll: async () => Object.entries({ ...(shows.rows ?? {}), ...(dimensionDelta ? { dimension: (shows.rows?.dimension ?? 0) + dimensionDelta } : {}) }).map(([kind, count]) => [`${kind}.count`, `${kind}\n${count + (kind === "wall" ? wallDelta : 0)}`]),
  });
  const page = {
    context: () => ({ newCDPSession: async () => ({ send: async (method: string, params: { type?: string }) => { if (params.type) inputs.push(`touch ${params.type}`); }, detach: async () => undefined }) }),
    locator,
    getByRole: (role: string, query?: { name?: unknown }) => locator(`role=${role} ${String(query?.name ?? "")}`),
    getByText: (text: unknown) => locator(`text=${String(text)}`),
    keyboard: { press: async (key: string) => { inputs.push(`key ${key}`); if (key === "Tab") tabs++; if (keyboard && key === "ControlOrMeta+Enter") { placements++; if (shows.keyboardWall && placements === 2) wallDelta = shows.keyboardWall.wallDelta ?? 1; if (shows.keyboardDimension && placements === 3) dimensionDelta = shows.keyboardDimension.dimensionDelta ?? 1; } if (key === "ControlOrMeta+z" && !keyboard?.undoNoop) { wallDelta = 0; dimensionDelta = 0; } }, type: async (text: string) => { inputs.push(`type ${text}`); }, down: async (key: string) => { inputs.push(`down ${key}`); }, up: async (key: string) => { inputs.push(`up ${key}`); } },
    mouse: { wheel: async () => undefined, click: async (x: number, y: number, options?: { button?: string }) => { inputs.push(`${options?.button ?? "left"} ${Math.round(x)},${Math.round(y)}`); }, dblclick: async () => { inputs.push("double"); }, move: async () => undefined, down: async () => { inputs.push("drag"); }, up: async () => undefined },
    screenshot: async ({ path }: { path?: string }) => { if (path) inputs.push(`shot ${path.split("/").at(-1)}`); return Buffer.from("part"); },
    waitForTimeout: async () => undefined,
    waitForEvent: async (name: string) => (name === "download" ? { saveAs: async () => undefined } : { setFiles: async () => undefined }),
    url: () => keyboard?.navigateAt === placements ? "http://elsewhere.invalid/" : "http://127.0.0.1:1/",
    goto: async () => undefined,
    reload: async () => undefined,
    evaluate: async (script: unknown, argument?: { audit?: boolean; items?: boolean; shown?: boolean; kind?: string; chosen?: boolean; offset?: boolean; kept?: boolean; shows?: string }) => {
      if (typeof script === "string") return { rows: [{ changeMs: 40 }] };
      if (argument?.items) return Array.from({ length: listed++ % 2 }, () => `${argument.kind} 1`);
      if (argument?.kept) return true;
      if (argument?.shows) return true;
      if (argument?.chosen) return "Wall 1";
      if (argument?.offset) { const tops = shows.scroll ?? [400]; return { top: tops[Math.min(asked++, tops.length - 1)], room: 800 }; }
      if (argument?.shown) return shows.item ?? { selected: true, inView: true };
      if (argument?.audit) return shows.labels ?? { raw: [], cut: [] };
      return { share: 0.2, box: { left: 0.1, top: 0.2, width: 0.6, height: 0.6 * (6.3 / 10.3) * 1.25 } };
    },
  };
  return { page, inputs };
}
