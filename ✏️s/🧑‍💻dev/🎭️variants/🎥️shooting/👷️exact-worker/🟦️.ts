import { serveExactSolidWorker } from "../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/👷️exact-worker/🟦️.ts";
import { SemioGeometrySession } from "../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts";

serveExactSolidWorker(self as unknown as Parameters<typeof serveExactSolidWorker>[0], () => new SemioGeometrySession());
