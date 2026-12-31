import { expect, test } from "bun:test";
import { BrowserCustodyUnavailableV1, withBrowserCustodyV1 } from "../🔒️custody/🟦️.ts";

test("missing browser locks identify custody as unavailable", async () => {
  await expect(withBrowserCustodyV1(undefined, "document", async () => {})).rejects.toBeInstanceOf(BrowserCustodyUnavailableV1);
});
