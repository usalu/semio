/** 📷️ Test aid for a program that dies when the plan camera and another command publish presence at the same time (finding 25 of `browser-findings-1223.md`): in this browser only, a camera command waits until no other command ran for `QUIET_MS`, and any command waits until the last camera command is `QUIET_MS` old. Switched on by `BIM_HOLD_CAMERA=1`; results reached with it say nothing about that fault. */
const QUIET_MS = 350;

export async function holdCamera(page: any): Promise<void> {
  await page.route(/program-dispatch|%F0%9F%9A%80%EF%B8%8Fprogram-dispatch/u, async (route: any) => {
    const response = await route.fetch();
    const body: string = await response.text();
    const gate = `
const __hold = (globalThis.__hold ??= { camera: -1e9, other: -1e9, chain: Promise.resolve() });
const __held = (action) => { const camera = action?.action === "setCamera" || /setCamera/.test(action?.commandAddress?.commandId ?? "");
  const turn = __hold.chain.then(async () => { for (;;) { const wait = ${QUIET_MS} - (performance.now() - (camera ? __hold.other : __hold.camera)); if (wait <= 0) break; await new Promise((resolve) => setTimeout(resolve, wait)); } __hold[camera ? "camera" : "other"] = performance.now(); });
  __hold.chain = turn; return turn; };
`;
    const patched = body.replace(/await invokeProgramInputV1\(/u, "await (await __held(action), invokeProgramInputV1)(");
    if (patched === body) throw new Error("the camera hold found no place to wait at");
    await route.fulfill({ response, body: patched + gate });
  });
}
