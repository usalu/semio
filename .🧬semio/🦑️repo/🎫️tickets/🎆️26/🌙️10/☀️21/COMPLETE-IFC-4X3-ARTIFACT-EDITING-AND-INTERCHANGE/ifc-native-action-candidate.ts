/** 🧱 Candidate interaction for the existing native IFC demo Details field. */
import workflow from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🏗️ifc/🔣️.json";
import { detailsControlSelector } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts";
import type { openedInputCandidateV1 } from "./ifc-opened-input-candidate";

type Input = ReturnType<typeof openedInputCandidateV1>;
/** ✏️ Reuses the source-owned Details control path; it does not establish a shared seed or Hub commit. */
export async function editIfcDemoNameCandidateV1(port: Input, scope: string, before: string, after: string) {
  if (!scope || before === after) throw Error("Scoped distinct edit required");
  const selector = scope + " " + detailsControlSelector(workflow.wall.field, "text");
  if (await port.inputValue(selector) !== before) throw Error("Displayed IFC preimage differs");
  await port.fill(selector, after);
  await port.ui.press(selector, "Enter");
  await port.blur(selector);
  if (await port.inputValue(selector) !== after) throw Error("Displayed IFC readback differs");
  return { selector, before, after };
}
