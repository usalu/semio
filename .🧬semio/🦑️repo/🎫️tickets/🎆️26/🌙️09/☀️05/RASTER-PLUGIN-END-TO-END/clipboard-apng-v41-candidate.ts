import { repairClipboardConstruction } from "./clipboard-apng-construction-fix.ts";
import { buildChooserAnimated } from "./chooser-animated-fault-candidate.ts";

export async function buildV41SourcesV1(v4Sources: Map<string,string>): Promise<Map<string,string>> {
  const repaired = repairClipboardConstruction(v4Sources);
  const { candidate } = await buildChooserAnimated(repaired);
  return candidate;
}
