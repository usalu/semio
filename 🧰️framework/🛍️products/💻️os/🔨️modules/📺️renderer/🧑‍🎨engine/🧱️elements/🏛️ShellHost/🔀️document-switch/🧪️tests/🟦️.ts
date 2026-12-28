import { expect, test } from "bun:test";
import cases from "./🔣️.json" with { type: "json" };
import { DOCUMENT_SWITCH_CONTRACT_V1, returnsFocusV1, createDocumentSwitchesV1, documentSwitchAdmissionV1, documentSwitchTextV1 } from "../🟦️.ts";

test("a running switch refuses what a person does and lets the program finish", () => {
  for (const row of cases.admissions) expect(documentSwitchAdmissionV1(row)).toBe(row.expected as "pass");
});

test("a later choice aborts the earlier one and only its own end clears the switch", () => {
  const switches = createDocumentSwitchesV1();
  const seen: (string | null)[] = [];
  switches.subscribe(() => seen.push(switches.current()?.name ?? null));
  const first = switches.begin("Sample"), second = switches.begin("Blank");
  expect(first.signal.aborted).toBe(true);
  expect(second.signal.aborted).toBe(false);
  first.end();
  expect(switches.current()).toBe(second);
  second.end();
  second.end();
  expect(seen).toEqual(["Sample", "Blank", null]);
});

test("the words name the document in both languages, also with replacement characters in its name", () => {
  expect(documentSwitchTextV1("en-US", "opening", "$& Draft")).toContain("Opening $& Draft…");
  expect(documentSwitchTextV1("de-CH", "opening", "Entwurf")).toStartWith("Entwurf wird geöffnet");
  expect(documentSwitchTextV1("de", "cancel")).toBe("Öffnen abbrechen");
  expect([documentSwitchTextV1("en", "soon"), documentSwitchTextV1("de", "soon")]).toEqual(["Opening…", "Wird geöffnet…"]);
  expect(DOCUMENT_SWITCH_CONTRACT_V1.explainAfterMs).toBeLessThan(DOCUMENT_SWITCH_CONTRACT_V1.slowLoadOfferMs);
});

test("a switch is settled only when every load it counted has reported, also one announced after the wait began", async () => {
  const switches = createDocumentSwitchesV1();
  const running = switches.begin("Blank");
  const seen: boolean[] = [];
  const waited = running.settled().then((loaded) => seen.push(loaded));
  const done = running.track();
  await Promise.resolve();
  expect(seen).toEqual([]);
  done(true);
  await waited;
  expect(seen).toEqual([true]);
  const failing = switches.begin("Broken");
  failing.track()(false);
  expect(await failing.settled()).toBe(false);
  const cancelled = switches.begin("Slow");
  cancelled.track();
  const answer = cancelled.settled();
  cancelled.cancel();
  expect(await answer).toBe(false);
});

test("the focus goes back after a cover only when nobody moved it on", () => {
  const cover = { contains: (node: string) => node === "cancel" };
  expect(["cancel", "body", null, "a list outside"].map((active) => returnsFocusV1(active, "body", cover))).toEqual([true, true, true, false]);
});
