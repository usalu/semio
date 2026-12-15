import {measure} from "./📏️measure.ts";

const loaded=await Promise.resolve(3);
let counter=0,limit=loaded;

/** 🔁️ Fixture product: one module-level counter shared by its functions, a top-level await and a multi-declarator statement. */
export const bumpV1=():number=>++counter;

/** 🔁️ Fixture product: reads the shared counter plus the limit. */
export const readV1=():number=>counter+limit;

/** 🔁️ Fixture product: uses an import and the limit. */
export const measuredV1=(name:string):number=>measure(name)+limit;
