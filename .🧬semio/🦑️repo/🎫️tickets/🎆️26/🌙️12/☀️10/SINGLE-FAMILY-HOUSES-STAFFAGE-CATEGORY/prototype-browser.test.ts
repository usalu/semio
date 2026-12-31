import { expect, test } from "vitest";
import adapter from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/🏠️house-viewer/🟦️.ts";

test("the house-viewer adapter against the selected local site", async () => {
  if (process.env.STAFFAGE_VERIFY_LOCAL_RELEASE === "1") delete process.env.TEACHING_ARCHITECTURE_STAFFAGE_URL;
  else process.env.TEACHING_ARCHITECTURE_STAFFAGE_URL = "http://127.0.0.1:6076/";
  process.env.TEACHING_ARCHITECTURE_STAFFAGE_BROWSER_CHANNEL = "chrome";
  const { subject, oracle } = adapter.scenarios["house-camera"];
  expect(await subject()).toEqual(await oracle());
}, 900_000);
