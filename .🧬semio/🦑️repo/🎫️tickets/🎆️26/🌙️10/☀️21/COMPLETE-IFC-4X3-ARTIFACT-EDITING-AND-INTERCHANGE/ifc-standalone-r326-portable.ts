/** 📦 Builds the exact material precision and sharp IFC2X3 I-profile release. */
import {r326Changes,r326Run} from "./ifc-r326-source.ts";
export const {updates,plan}=r326Changes();
if(import.meta.main)await r326Run({updates,plan});
