import { expect, test } from "bun:test";
import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { routeWitnessOfferV1 } from "./🟦️.ts";

const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: 26 as const, activationGeneration: "1", instanceId: 0, surfaceRevision: 1, actionSequence: 1 };
const offer = { kind: "browser-actor-witness-offer" as const, clientInstanceId: "client", owner, offerId: 1, bytes: Array.from(new TextEncoder().encode(JSON.stringify({ kind: "fragment" }))) };

test("worker witness routing accepts only the current session and exact mailbox", async () => {
  let calls = 0;
  const actions = { receiveCommitWitnessFragment: (actual: unknown) => { calls++; expect(actual).toEqual(owner); return true; }, receiveCommitWitnessTerminal: async () => false } as any;
  const entry = { clientInstanceId: "client", session: { instanceId: 7 } };
  let retained = { clientInstanceId: "client", activationGeneration: "1", verifiedSurfaceId: "v", sessionInstanceId: 7, actions };
  const answers: unknown[] = [];
  const send = (answer: any) => answers.push(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(answer)));
  await routeWitnessOfferV1({ ...offer, clientInstanceId: "foreign" }, () => ({ entry, retained }), send);
  await routeWitnessOfferV1({ ...offer, owner: { ...owner, activationGeneration: "2" } }, () => ({ entry, retained }), send);
  expect(calls).toBe(0);
  await routeWitnessOfferV1(offer, () => ({ entry, retained }), send);
  expect(calls).toBe(1);
  expect(answers).toEqual([{ kind: "browser-actor-witness-answer", clientInstanceId: "client", owner, offerId: 1, accepted: true }]);
  actions.receiveCommitWitnessTerminal = async () => { retained = { ...retained, actions: {} as any }; return true; };
  await routeWitnessOfferV1({ ...offer, bytes: Array.from(new TextEncoder().encode(JSON.stringify({ kind: "terminal" }))) }, () => ({ entry, retained }), send);
  expect(answers).toHaveLength(1);
});

test("worker replacement during terminal verification cannot acknowledge", async () => {
  let live = true;
  const entry = { clientInstanceId: "client", session: { instanceId: 7 } };
  const retained = { clientInstanceId: "client", activationGeneration: "1", verifiedSurfaceId: "v", sessionInstanceId: 7, actions: { receiveCommitWitnessFragment: () => false, receiveCommitWitnessTerminal: async () => { live = false; return true; } } as any };
  const answers: unknown[] = [];
  await routeWitnessOfferV1({ ...offer, bytes: Array.from(new TextEncoder().encode(JSON.stringify({ kind: "terminal" }))) }, () => ({ entry: live ? entry : undefined, retained }), answer => answers.push(answer));
  expect(answers).toHaveLength(0);
});
