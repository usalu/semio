/** 🏷️ The name of the window a surface draws, handed to the scene host whose element takes the focus. */
import { createContext, useContext } from "../../⚛️react-port/🟦️.ts";

export const SurfaceNameContext = createContext<string | undefined>(undefined);

/** 🏷️ The surrounding surface's window name, else the host's own generic one. */
export function useSurfaceNameV1(fallback: string): string {
  return useContext(SurfaceNameContext) ?? fallback;
}
