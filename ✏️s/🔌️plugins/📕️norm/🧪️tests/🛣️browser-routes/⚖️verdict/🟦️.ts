import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import table from "../🧫️fixtures/🔣️.json" with {type:"json"};

/** 📜️ The limits, selectors and timeouts of the Norm browser route suite.
 * @see ../🧬️schema/🔣️.json */
export const NORM_ROUTE_POLICY_V1=schema.definitions.Policy.const;
export type NormRouteCheckV1=(typeof NORM_ROUTE_POLICY_V1)["checks"][number];
export type NormRouteRowV1=(typeof table)["routes"][number];
export type NormRemedyRowV1=typeof table.remedy;
export type NormLocaleV1=(typeof table.locales)[number];
export type NormRouteEvidenceV1=Readonly<{id:string;locale:NormLocaleV1;lang:string;texts:readonly string[];unnamed:number;shell:Readonly<{shellReady?:string;shellError?:string}>;draw?:Readonly<{revision:string;vertices:number}>|null;archiveReceipts:number;picker?:Readonly<{initial:string;selected:string;restored:string;draws:Readonly<{selected:string;restored:string}>}>|null;faults:readonly string[];failedRequests:readonly string[];error?:string;pane:Readonly<{errors:number;overviewButton:boolean;windows:number}>}>;
export type NormRemedyEvidenceV1=Readonly<{before:Readonly<{percent:number;status:string}>;after:Readonly<{percent:number;status:string}>;undo:Readonly<{percent:number;status:string}>;revisions:readonly string[];actions:Readonly<Record<string,string>>;faults:readonly string[];failedRequests:readonly string[];error?:string}>;

/** ⚖️ The checks a route fails, from the evidence a browser run collected: the shell published its ready state for this route, a canvas drew vertices, the fixture picker selected a distinct example and restored the curated one with a new geometry revision each time, the archive loads were acknowledged (initial, selected, restored), no runtime fault, failed request or probe error, and the pane mounted without error, with its overview button and windows.
 * @see ../🧫️fixtures/🔣️.json */
export function failedRouteChecksV1(evidence:NormRouteEvidenceV1,row:Pick<NormRouteRowV1,"id"|"minimumWindows"|"shared">,policy=NORM_ROUTE_POLICY_V1,english?:NormRouteEvidenceV1):readonly NormRouteCheckV1[]{
 const failed:NormRouteCheckV1[]=[],picker=evidence.picker;
 if(evidence.shell.shellReady!==row.id||evidence.shell.shellError!==undefined)failed.push("route-loads");
 if(!evidence.draw||!(evidence.draw.vertices>0))failed.push("canvas-draws");
 if(!picker||picker.initial===""||picker.selected===picker.initial||picker.restored!==picker.initial||!evidence.draw||picker.draws.selected===evidence.draw.revision||picker.draws.restored===picker.draws.selected)failed.push("picker-roundtrip");
 if(evidence.archiveReceipts<policy.receiptsPerPicker)failed.push("archive-receipts");
 if(evidence.faults.length>0||evidence.failedRequests.length>0||evidence.error!==undefined)failed.push("zero-faults");
 if(evidence.pane.errors>0||!evidence.pane.overviewButton||evidence.pane.windows<row.minimumWindows)failed.push("pane");
 if(!localeSound(evidence,row,policy,english))failed.push("locale");
 return failed;
}

const expressions=(patterns:readonly string[]):readonly RegExp[]=>patterns.map(pattern=>new RegExp(pattern,"iu"));

/** 🗣️ The texts of a locale run that are missing translations: raw keys, template markers and missing-translation markers, and (only when the English run of the same route is given) texts that fell back to English, i.e. appear unchanged in both runs, are sentence-like (a word of four letters or more), do not match a shared pattern of the policy and are not listed as shared by the route. */
export function untranslatedTextsV1(evidence:NormRouteEvidenceV1,row:Pick<NormRouteRowV1,"shared">,policy=NORM_ROUTE_POLICY_V1,english?:NormRouteEvidenceV1):readonly string[]{
 const raw=expressions(policy.rawKeyPatterns),shared=expressions(policy.sharedPatterns),word=new RegExp(policy.wordPattern,"iu"),other=new Set(evidence.locale!=="en"&&english!==undefined?english.texts:[]);
 return evidence.texts.filter(text=>raw.some(pattern=>pattern.test(text))||other.has(text)&&word.test(text)&&!shared.some(pattern=>pattern.test(text))&&!row.shared.includes(text)&&!policy.sharedTexts.includes(text));
}

const localeSound=(evidence:NormRouteEvidenceV1,row:Pick<NormRouteRowV1,"shared">,policy:typeof NORM_ROUTE_POLICY_V1,english?:NormRouteEvidenceV1):boolean=>evidence.lang===evidence.locale&&evidence.unnamed===0&&untranslatedTextsV1(evidence,row,policy,english).length===0;

/** 🩹 Whether the EN 1992 remedy cycle held: the fixture starts over its limit and failing, Apply brings it to the limit or below with a passing status, Undo restores the exact utilization and the failing status, every geometry revision (opening, fixture, apply, undo) is new, every named action was applied, and nothing faulted.
 * @see ../🧫️fixtures/🔣️.json */
export function failedRemedyChecksV1(evidence:NormRemedyEvidenceV1,remedy:NormRemedyRowV1=table.remedy,policy=NORM_ROUTE_POLICY_V1):readonly string[]{
 const fail=new RegExp(remedy.failPattern,"u"),pass=new RegExp(remedy.passPattern,"u");
 const sound=evidence.before.percent>remedy.limitPercent&&fail.test(evidence.before.status)&&evidence.after.percent<=remedy.limitPercent&&pass.test(evidence.after.status)&&evidence.undo.percent===evidence.before.percent&&fail.test(evidence.undo.status)
  &&evidence.revisions.length>=4&&evidence.revisions.every((revision,index)=>index===0||revision!==evidence.revisions[index-1])
  &&remedy.actions.every(action=>evidence.actions[action]==="applied")&&evidence.faults.length===0&&evidence.failedRequests.length===0&&evidence.error===undefined;
 return sound?[]:[policy.remedyCheck];
}
