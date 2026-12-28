/** 🖱️ The reads of one window's utility and tool registers that its input surfaces gate on. */
import { activeInputReaderV1, type ActiveInputCellV1 } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

export function windowInputReadersV1(utility: ActiveInputCellV1<string | null>, tool: ActiveInputCellV1<string | null>) {
  return { readWindowUtility: activeInputReaderV1(utility), readTool: activeInputReaderV1(tool) };
}
