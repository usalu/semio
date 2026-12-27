import table from "./🔣️.json" with { type: "json" };
import { storeReceiptOutputV1 } from "../../../🧾️store-receipt/🟨️.mjs";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const family = id => { const row = table.families.find(candidate => candidate.id === id); if (!row) throw refuseBuildV1("invalid","snapshot.unknown-generated-target-family",{id:String(id)}); return row; };
const escape = text => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
const fill = (template, values) => template.replace(/\{(\w+)\}/gu, (whole, key) => Object.hasOwn(values, key) ? values[key] : whole);
const expression = row => new RegExp("^" + row.name.split(/(\{\w+\})/u).map(part => /^\{\w+\}$/u.test(part) ? "(?<" + part.slice(1, -1) + ">" + table.variables[part.slice(1, -1)] + ")" : escape(part)).join("") + "$", "u");

/** 🏷️ The name one generated target family gives to one set of variables (variant, renderer, transport, profile).
 * @see ./🔣️.json */
export const generatedTargetNameV1 = (id, values) => fill(family(id).name, values);

/** 📤️ The declared outputs of one generated target, `{receipt}` standing for its store receipt below the project root.
 * @see ./🔣️.json */
export const generatedTargetOutputsV1 = (id, values) => family(id).outputs.map(output => output === "{receipt}" ? storeReceiptOutputV1(generatedTargetNameV1(id, values)) : fill(output, values));

/** 🔎️ The family of an owner whose name matches one target name, with the variables it names and its outputs; nothing when the owner generates no such target.
 * @see ./🔣️.json */
export function matchGeneratedTargetV1(owner, target) {
  for (const row of table.families) {
    const match = row.owner === owner ? expression(row).exec(target) : null;
    if (match) return { id: row.id, values: { ...match.groups }, outputs: generatedTargetOutputsV1(row.id, match.groups) };
  }
  return undefined;
}

/** 🧩️ Cargo component target recognized by both snapshot selection and project inference.
 * @see ./🔣️.json */
export const generatedCargoComponentTargetV1=Object.freeze({
 ...table.componentTarget,
 kinds:Object.freeze([...table.componentTarget.kinds]),
 output:storeReceiptOutputV1(table.componentTarget.name),
});

/** 🧩️ Model-only component target with its own store receipt. */
export const generatedCargoComponentModelTargetV1=Object.freeze({name:table.componentModelTarget.name,output:storeReceiptOutputV1(table.componentModelTarget.name)});

/** ✍️ Names the uncached release descriptor authoring target for one component. */
export const generatedCargoComponentDescribeTargetV1=Object.freeze({...table.componentDescribeTarget});

/** 🏷️ Whether Cargo declares its package as a plugin or extension component. */
export function hasGeneratedCargoComponentV1(manifest){
 const metadata=manifest?.package?.metadata;
 return typeof metadata?.component?.package==="string"&&metadata.component.package.length>0&&generatedCargoComponentTargetV1.kinds.includes(metadata.semio?.["component-kind"]);
}

/** 📦️ Whether the component package declares the exact library form expected by the target. */
export function hasGeneratedCargoComponentLibraryV1(manifest){
 const types=manifest?.lib?.["crate-type"];
 return Array.isArray(types)&&types.length===1&&types[0]===generatedCargoComponentTargetV1.crateType;
}

/** 🎯 Projects the intrinsic model target of one canonical Cargo manifest, without granting execution authority. */
export function generatedCargoComponentModelArgumentsV1(manifest,manifestPath){
 if(!hasGeneratedCargoComponentV1(manifest))return undefined;
 if(!hasGeneratedCargoComponentLibraryV1(manifest))throw Error(`Component ${manifest.package.metadata.component.package} must be a cdylib-only component crate: ${manifestPath}`);
 if(typeof manifestPath!=="string"||/[\\<>:"|?*\x00-\x1f]/u.test(manifestPath)||manifestPath.split("/").some(part=>!part||part==="."||part==="..")||(manifestPath!=="Cargo.toml"&&!manifestPath.endsWith("/Cargo.toml")))throw Error("Canonical relative component manifest required");
 return Object.freeze([table.componentModelTarget.driver,"component","--manifest",manifestPath,"--facet","model"]);
}
