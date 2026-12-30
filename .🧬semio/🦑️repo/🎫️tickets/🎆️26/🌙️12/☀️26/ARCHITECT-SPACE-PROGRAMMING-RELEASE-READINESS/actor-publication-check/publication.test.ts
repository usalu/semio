import { expect, it, vi } from "vitest";
import { BrowserActorPublicationError, publishAcknowledgedInputV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/publication.ts";

it("acknowledges each publication and retains completion only for successful or rejected results", async () => {
  const actions = { acknowledgePublication: vi.fn(() => true), releaseOperationCompletion: vi.fn(() => true) };
  const applied = {outcome:"applied"} as never, rejected = {outcome:"rejected"} as never;
  await publishAcknowledgedInputV1(actions, applied, async () => "applied");
  await publishAcknowledgedInputV1(actions, rejected, async () => "unavailable");
  expect(actions.releaseOperationCompletion).not.toHaveBeenCalled();
  await expect(publishAcknowledgedInputV1(actions, applied, async () => "unavailable")).rejects.toBeInstanceOf(BrowserActorPublicationError);
  const cause = new Error("refresh failed");
  await expect(publishAcknowledgedInputV1(actions, applied, async () => { throw cause; })).rejects.toMatchObject({ cause });
  expect(actions.releaseOperationCompletion).toHaveBeenCalledTimes(2);
  expect(actions.acknowledgePublication.mock.calls.map(call => call[1])).toEqual(["applied", "unavailable", "unavailable", "unavailable"]);
});
