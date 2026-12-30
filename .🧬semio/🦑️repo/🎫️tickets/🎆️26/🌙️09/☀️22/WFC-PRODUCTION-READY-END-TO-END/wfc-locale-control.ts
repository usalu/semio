import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { TOOL_RUN_LABELS } from "../../../../../../../🧰️framework/🔨️modules/⏯️tool-run/🏷️actions-labels/🟦️.ts";

const terminalKeys = {complete:"stateComplete",finalized:"stateFinalized",aborted:"stateAborted",faulted:"stateFaulted"} as const;
type Locale = "en" | "de";
type Terminal = keyof typeof terminalKeys;

/** 🏷️ Reads the selected artifact's authored Fill definition rather than duplicating its label. */
export function fillLabelForV1(workspace:string, examplesDirectory:string, locale:Locale):string {
 const tools = join(workspace,dirname(examplesDirectory),"✏️editor/🎭️modes/✏️edit/🛠️tools");
 const folders = readdirSync(tools,{withFileTypes:true}).filter(row=>row.isDirectory() && row.name.endsWith("fill"));
 if (folders.length !== 1) throw Error("Exactly one authored Fill owner required");
 const source = readFileSync(join(tools,folders[0]!.name,"🦀️.rs"),"utf8");
 const labels = [...source.matchAll(/ToolDefinition::new\(TOOL_ID,\s*LocalizedLabel::native\(("(?:[^"\\]|\\.)*"),\s*("(?:[^"\\]|\\.)*")\)/gu)];
 if (labels.length !== 1) throw Error("Exactly one bilingual Fill label required");
 return JSON.parse(labels[0]![locale === "en" ? 1 : 2]!);
}

/** 🚦️ Identifies a terminal status only in its selected locale. */
export function terminalStateV1(text:string, locale:Locale):Terminal|null {
 for (const [state,key] of Object.entries(terminalKeys) as [Terminal,typeof terminalKeys[Terminal]][]) {
  const label=TOOL_RUN_LABELS[key][locale];
  if (text.startsWith(label)) return state;
 }
 return null;
}

/** 🔎️ Observes either locale before checking the selected one, so wrong-language terminal output fails promptly. */
export function anyTerminalPatternV1():RegExp {
 const labels=Object.values(terminalKeys).flatMap(key=>[TOOL_RUN_LABELS[key].en,TOOL_RUN_LABELS[key].de]);
 return new RegExp("^(?:"+labels.map(label=>label.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&")).join("|")+")","u");
}
