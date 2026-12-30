/** 🛠️ The tool a program is armed with. Every program keeps its own, so a window without the focus is drawn with its own
 * program's tool and never with the focused one's. */
import type { VersionedRegisterCellV1 } from "../../🎯️input-ledger/🟦️.ts";
import { focusedProgramKeyV1, type FocusedProgramV1 } from "../../🪟️spawned-program/🟦️.ts";

/** 🔎️ `focused` is the register and value the shell holds for the focused program, which lead the register while the focus moves. */
export function toolOfProgramV1(registers: Readonly<{ forApp(key: string): VersionedRegisterCellV1<string | null> }>, program: FocusedProgramV1, focused: Readonly<{ cell: VersionedRegisterCellV1<string | null>; toolId: string | null }>): string | undefined {
  const cell = registers.forApp(focusedProgramKeyV1(program));
  return (cell === focused.cell ? focused.toolId : cell.read().value) ?? undefined;
}
