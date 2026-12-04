/** 📸️ Program snapshot shares the exact artifact-lane document contract. */

import { parseProgramArtifact, type ProgramArtifact } from "../🟦️.ts";

export type ProgramSnapshot = ProgramArtifact;

export const parseProgramSnapshot = parseProgramArtifact;

export * from "./🛡️guard/🟦️.ts";
export * from "./🧩️entities-shared/🟦️.ts";
export * from "./🏗️entities-program-structure/🟦️.ts";
export * from "./📐️entities-requirements/🟦️.ts";
export * from "./🗂️entities-records/🟦️.ts";
