import type { DocumentLibraryPropsV1 } from "../../🟦️.tsx";

/** 🧤️ Runs the work to completion as an uncontested browser tab. */
export const protect: DocumentLibraryPropsV1["protect"] = async (_id, work) => {
  await work();
  return "done";
};
