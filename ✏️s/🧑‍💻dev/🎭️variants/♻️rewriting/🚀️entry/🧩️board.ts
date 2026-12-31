import { createPuzzleBoardSession } from "@semio-tech/puzzle-2d";
import type { AppSurfaceSessionFactory } from "@semio-tech/framework/canvas/react-renderer";

export const REWRITING_BOARD_SESSION_FACTORIES: readonly AppSurfaceSessionFactory[] = [
  { kind: "board-2d", pluginId: "trinity", appId: "s.trinity.rewriting@1/*#editor", create: createPuzzleBoardSession },
  { kind: "board-2d", pluginId: "trinity", appId: "s.trinity.rewriting@1/*#viewer", create: createPuzzleBoardSession },
];
