import { test, expect, spyOn } from "bun:test";
import { guestRefusalFaultV1, settledFaultNoticeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { syncShellLabelLocale } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
const message = `importProgram cannot read \"bad.xlsx\": csv error: table elements has multiple id columns`;
const row = {code:"architect.import-invalid",label:{native:{en:"{detail}",de:"{detail}"},reuse:{en:"{detail}",de:"{detail}"}}};
test("the actor string retains the message but not the notice parameter", () => {
  syncShellLabelLocale("en");
  const fault = guestRefusalFaultV1(`action-guest-refused: architect.import-invalid: ${message}`)!;
  expect(fault.message).toBe(message);
  expect(fault.params).toBeUndefined();
  const logged = spyOn(console, "error").mockImplementation(() => {});
  try {
    const notice = settledFaultNoticeV1(fault, {faultNotices:[row]}, "native");
    expect(notice.code).toBe(row.code);
    expect(notice.kind).toBe("error");
    expect(notice.text).toContain(message);
    expect(logged).toHaveBeenCalled();
    const structured = settledFaultNoticeV1({...fault, params:{detail: message}}, {faultNotices:[row]}, "native");
    expect(structured.text).toBe(message);
    expect(logged).toHaveBeenCalledTimes(1);
  } finally { logged.mockRestore(); }
});
