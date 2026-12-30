import { mock } from "bun:test";
import * as actual from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts";
mock.module("../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts", () => ({ ...actual, decodeReplayEnvelope: () => { throw new Error("unrelated replay codec unavailable"); }, encodeReplayEnvelope: () => { throw new Error("unrelated replay codec unavailable"); } }));
