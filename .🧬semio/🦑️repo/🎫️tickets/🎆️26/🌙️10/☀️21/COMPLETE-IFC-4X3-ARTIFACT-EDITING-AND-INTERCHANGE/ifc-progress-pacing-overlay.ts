import {resolve} from "node:path";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export function paceProgressSource(input:string):string {
  const before=`  const progress: NonNullable<IfcIoControl["progress"]> = ({ phase, completed, total }) => {
    if (operation?.controller !== controller || signal.aborted) return;
    setStatus(kind === "opening" && phase === "prototype-preview" ? "preview" : kind === "opening" && phase === "edition-detect" ? "editionDetect" : kind === "opening" && phase === "edition-header" ? "editionHeader" : kind, total > 0 ? completed + " / " + total : "");
  };`;
  if(input.split(before).length!==2)throw Error("Editor progress anchor changed");
  return input.replace(before,`  const progressIntervalMs = 50;
  let previousProgressLabel: Label | undefined;
  let nextProgressAt = 0;
  const progress: NonNullable<IfcIoControl["progress"]> = ({ phase, completed, total }) => {
    if (operation?.controller !== controller || signal.aborted) return;
    const label = kind === "opening" && phase === "prototype-preview" ? "preview" : kind === "opening" && phase === "edition-detect" ? "editionDetect" : kind === "opening" && phase === "edition-header" ? "editionHeader" : kind;
    const now = performance.now();
    if (label === previousProgressLabel && now < nextProgressAt) return;
    previousProgressLabel = label;
    nextProgressAt = now + progressIntervalMs;
    setStatus(label, total > 0 ? completed + " / " + total : "");
  };`);
}
