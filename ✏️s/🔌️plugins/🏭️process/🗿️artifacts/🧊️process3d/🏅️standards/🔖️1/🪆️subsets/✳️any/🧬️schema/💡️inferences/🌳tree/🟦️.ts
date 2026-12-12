/** 🌳️ `tree` — the derivation tree of a process3d document: steps consume one piece and yield output pieces. Schema: ./🔣️.json */

export type PieceState = "leaf" | "consumed" | "pending";
export type StepState = "evaluated" | "disabled" | "pending" | "missingInput" | "failed";
export type TreeMeasureKind = "cut" | "drill" | "attach";

export interface TreeBoundingBox {
  min: [number, number, number];
  max: [number, number, number];
}

export interface PieceNode {
  id: string;
  producer: string | null;
  index: number;
  state: PieceState;
  volume: number;
  bounds: TreeBoundingBox;
  step: StepNode | null;
}

export interface AttachmentNode {
  id: string;
  step: string;
  volume: number;
  bounds: TreeBoundingBox;
}

export interface StepNode {
  id: string;
  label: string;
  kind: TreeMeasureKind;
  input: string;
  enabled: boolean;
  state: StepState;
  attachment: AttachmentNode | null;
  outputs: PieceNode[];
}

export interface ProcessTree {
  root: PieceNode;
  leaves: string[];
  detached: StepNode[];
}

/** 🪪️ The id of the `index`-th output piece of step `stepId`. */
export const pieceId = (stepId: string, index: number): string => `${stepId}#${index}`;

/** 📎️ The id of the component an attach step fuses on. */
export const attachmentId = (stepId: string): string => `${stepId}@component`;
