/** 📦 Builds the ten guarded R323 source paths. */
import {r323Candidate,r323Command} from "./ifc-r323-source.ts";

export const {updates,plan}=r323Candidate();
if(import.meta.main)await r323Command({updates,plan});
