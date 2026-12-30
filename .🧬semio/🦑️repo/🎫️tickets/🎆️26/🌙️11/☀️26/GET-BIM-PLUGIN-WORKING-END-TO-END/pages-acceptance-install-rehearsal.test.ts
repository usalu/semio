import { test } from "bun:test";
import { rehearsePagesAcceptanceV1 } from "./pages-acceptance-install-rehearsal.ts";

test("accepted evidence applies only in an isolated checkout and tampering is refused", async () => { await rehearsePagesAcceptanceV1(); }, 120000);
