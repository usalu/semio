import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="955bd39e238200b8676519505efbef65ca46b70a91617e55349fac24c10a43e7";
export function dropGateSource(input:string):string {
 const rep=(a:string,b:string)=>{if(input.split(a).length!==2)throw Error("drop gate anchor: "+a);input=input.replace(a,b);};
 rep('function requestReplacement(read: (control: OperationControl) => Promise<OpenInput | undefined>, origin: HTMLElement): void {\n if (!locale || diagnosticDialog.open || draftChooser.open || recoveryPanel.isOpen() || replaceModel.open || (operation && operation.kind !== "opening")) return;', 'function replacementAvailable(language: typeof locale): language is NonNullable<typeof locale> {\n return !!language && !diagnosticDialog.open && !draftChooser.open && !recoveryPanel.isOpen() && !replaceModel.open && (!operation || operation.kind === "opening");\n}\nfunction requestReplacement(read: (control: OperationControl) => Promise<OpenInput | undefined>, origin: HTMLElement): void {\n if (!replacementAvailable(locale)) return;');
 rep('const acceptsFileDrop = () => !!locale && !diagnosticDialog.open && (!operation || operation.kind === "opening");','const acceptsFileDrop = () => replacementAvailable(locale);');
 return input;
}
export function register(){const before=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(before).digest("hex")!==preimage)throw Error("Drop gate preimage changed");const content=dropGateSource(before);plugin({name:"drop-gate",setup(build){build.onLoad({filter:/app[.]ts$/},args=>args.path===sourceFile?{contents:content,loader:"ts",resolveDir:dirname(sourceFile)}:undefined);}});}
