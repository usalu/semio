import { expect, test } from "bun:test";
import { serializeCommandIngressForActor, runBesideCommandIngressV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts";

test("a held host read blocks same actor input until the ingress holder releases", async () => {
  const ready = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const order: string[] = [];
  const holder = serializeCommandIngressForActor("held-read-proof", async () => { order.push("read-start"); ready.resolve(); await release.promise; order.push("read-end"); });
  await ready.promise;
  const input = serializeCommandIngressForActor("held-read-proof", async () => { order.push("undo"); });
  await serializeCommandIngressForActor("independent-actor-proof", async () => { order.push("other-actor"); });
  expect(order).toEqual(["read-start", "other-actor"]);
  release.resolve();
  await Promise.all([holder, input]);
  expect(order).toEqual(["read-start", "other-actor", "read-end", "undo"]);
});

test("beside ingress does not run until a holder boundary", async () => {
  const ready = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const order: string[] = [];
  const holder = serializeCommandIngressForActor("held-boundary-proof", async () => { ready.resolve(); await release.promise; order.push("read-end"); });
  await ready.promise;
  const beside = runBesideCommandIngressV1("held-boundary-proof", async () => { order.push("beside"); });
  expect(beside).not.toBeNull();
  await Promise.resolve();
  expect(order).toEqual([]);
  release.resolve();
  await Promise.all([holder, beside]);
  expect(order).toEqual(["read-end", "beside"]);
});
