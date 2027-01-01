/** 🪝️ Gives mounted world surfaces their viewport's pick gate. */
import { createContext, useContext } from "../../⚛️react-port/🟦️.ts";
import type { WorldPickGateV1 } from "./🟦️.ts";

export const WorldPickGateContext = createContext<WorldPickGateV1 | null>(null);

export function useWorldPickGateV1() {
  return useContext(WorldPickGateContext);
}
