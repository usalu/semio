/** 🧬️ Rewriting direct-mutation discriminated union and its diff and inverse dispatch. */
import type { EditWorkingGraph } from "./🖼️edit-working-graph/🟦️.ts";
import { diff as diffEditWorkingGraph } from "./🖼️edit-working-graph/🔺️diff/🟦️.ts";
import { inverse as inverseEditWorkingGraph } from "./🖼️edit-working-graph/↩️inverse/🟦️.ts";
import type { CreateRuleNode } from "./🟢️create-rule-node/🟦️.ts";
import { diff as diffCreateRuleNode } from "./🟢️create-rule-node/🔺️diff/🟦️.ts";
import { inverse as inverseCreateRuleNode } from "./🟢️create-rule-node/↩️inverse/🟦️.ts";
import type { ChangeRuleNode } from "./🔵️change-rule-node/🟦️.ts";
import { diff as diffChangeRuleNode } from "./🔵️change-rule-node/🔺️diff/🟦️.ts";
import { inverse as inverseChangeRuleNode } from "./🔵️change-rule-node/↩️inverse/🟦️.ts";
import type { DeleteRuleNode } from "./🔴️delete-rule-node/🟦️.ts";
import { diff as diffDeleteRuleNode } from "./🔴️delete-rule-node/🔺️diff/🟦️.ts";
import { inverse as inverseDeleteRuleNode } from "./🔴️delete-rule-node/↩️inverse/🟦️.ts";
import type { CreateRuleEdge } from "./🔗️create-rule-edge/🟦️.ts";
import { diff as diffCreateRuleEdge } from "./🔗️create-rule-edge/🔺️diff/🟦️.ts";
import { inverse as inverseCreateRuleEdge } from "./🔗️create-rule-edge/↩️inverse/🟦️.ts";
import type { ChangeRuleEdge } from "./🪢️change-rule-edge/🟦️.ts";
import { diff as diffChangeRuleEdge } from "./🪢️change-rule-edge/🔺️diff/🟦️.ts";
import { inverse as inverseChangeRuleEdge } from "./🪢️change-rule-edge/↩️inverse/🟦️.ts";
import type { DeleteRuleEdge } from "./✂️delete-rule-edge/🟦️.ts";
import { diff as diffDeleteRuleEdge } from "./✂️delete-rule-edge/🔺️diff/🟦️.ts";
import { inverse as inverseDeleteRuleEdge } from "./✂️delete-rule-edge/↩️inverse/🟦️.ts";
import type { RenameRuleVariable } from "./🏷️rename-rule-variable/🟦️.ts";
import { diff as diffRenameRuleVariable } from "./🏷️rename-rule-variable/🔺️diff/🟦️.ts";
import { inverse as inverseRenameRuleVariable } from "./🏷️rename-rule-variable/↩️inverse/🟦️.ts";
import type { EditCondition } from "./❓️edit-condition/🟦️.ts";
import { diff as diffEditCondition } from "./❓️edit-condition/🔺️diff/🟦️.ts";
import { inverse as inverseEditCondition } from "./❓️edit-condition/↩️inverse/🟦️.ts";
import type { SetAssignment } from "./📝️set-assignment/🟦️.ts";
import { diff as diffSetAssignment } from "./📝️set-assignment/🔺️diff/🟦️.ts";
import { inverse as inverseSetAssignment } from "./📝️set-assignment/↩️inverse/🟦️.ts";
import type { RemoveAssignment } from "./🧽️remove-assignment/🟦️.ts";
import { diff as diffRemoveAssignment } from "./🧽️remove-assignment/🔺️diff/🟦️.ts";
import { inverse as inverseRemoveAssignment } from "./🧽️remove-assignment/↩️inverse/🟦️.ts";
import type { SetParameterSpec } from "./🎛️set-parameter-spec/🟦️.ts";
import { diff as diffSetParameterSpec } from "./🎛️set-parameter-spec/🔺️diff/🟦️.ts";
import { inverse as inverseSetParameterSpec } from "./🎛️set-parameter-spec/↩️inverse/🟦️.ts";
import type { RemoveParameterSpec } from "./🗜️remove-parameter-spec/🟦️.ts";
import { diff as diffRemoveParameterSpec } from "./🗜️remove-parameter-spec/🔺️diff/🟦️.ts";
import { inverse as inverseRemoveParameterSpec } from "./🗜️remove-parameter-spec/↩️inverse/🟦️.ts";
import type { ChangeStrategy } from "./♟️change-strategy/🟦️.ts";
import { diff as diffChangeStrategy } from "./♟️change-strategy/🔺️diff/🟦️.ts";
import { inverse as inverseChangeStrategy } from "./♟️change-strategy/↩️inverse/🟦️.ts";
import type { ChangeParameterBinding } from "./🔧️change-parameter-binding/🟦️.ts";
import { diff as diffChangeParameterBinding } from "./🔧️change-parameter-binding/🔺️diff/🟦️.ts";
import { inverse as inverseChangeParameterBinding } from "./🔧️change-parameter-binding/↩️inverse/🟦️.ts";
import type { RemoveParameterBinding } from "./🧹️remove-parameter-binding/🟦️.ts";
import { diff as diffRemoveParameterBinding } from "./🧹️remove-parameter-binding/🔺️diff/🟦️.ts";
import { inverse as inverseRemoveParameterBinding } from "./🧹️remove-parameter-binding/↩️inverse/🟦️.ts";
import type { ChangeRuleLayoutPoint } from "./📐️change-rule-layout-point/🟦️.ts";
import { diff as diffChangeRuleLayoutPoint } from "./📐️change-rule-layout-point/🔺️diff/🟦️.ts";
import { inverse as inverseChangeRuleLayoutPoint } from "./📐️change-rule-layout-point/↩️inverse/🟦️.ts";
import type { RemoveRuleLayoutPoint } from "./🗑️remove-rule-layout-point/🟦️.ts";
import { diff as diffRemoveRuleLayoutPoint } from "./🗑️remove-rule-layout-point/🔺️diff/🟦️.ts";
import { inverse as inverseRemoveRuleLayoutPoint } from "./🗑️remove-rule-layout-point/↩️inverse/🟦️.ts";
import type { DragRuleNodes } from "./🫳️drag-rule-nodes/🟦️.ts";
import { diff as diffDragRuleNodes } from "./🫳️drag-rule-nodes/🔺️diff/🟦️.ts";
import { inverse as inverseDragRuleNodes } from "./🫳️drag-rule-nodes/↩️inverse/🟦️.ts";
import type { SetRuleLayoutPoints } from "./📍️set-rule-layout-points/🟦️.ts";
import { diff as diffSetRuleLayoutPoints } from "./📍️set-rule-layout-points/🔺️diff/🟦️.ts";
import { inverse as inverseSetRuleLayoutPoints } from "./📍️set-rule-layout-points/↩️inverse/🟦️.ts";
import type { RewritingArtifact } from "../🟦️.ts";
import type { MutationOutcome } from "./🧰️support/🟦️.ts";
export type { MutationOutcome, MutationCode } from "./🧰️support/🟦️.ts";

export type RewriteRuleMutation =
  | ({ mutation: "editWorkingGraph" } & EditWorkingGraph)
  | ({ mutation: "createRuleNode" } & CreateRuleNode)
  | ({ mutation: "changeRuleNode" } & ChangeRuleNode)
  | ({ mutation: "deleteRuleNode" } & DeleteRuleNode)
  | ({ mutation: "createRuleEdge" } & CreateRuleEdge)
  | ({ mutation: "changeRuleEdge" } & ChangeRuleEdge)
  | ({ mutation: "deleteRuleEdge" } & DeleteRuleEdge)
  | ({ mutation: "renameRuleVariable" } & RenameRuleVariable)
  | ({ mutation: "editCondition" } & EditCondition)
  | ({ mutation: "setAssignment" } & SetAssignment)
  | ({ mutation: "removeAssignment" } & RemoveAssignment)
  | ({ mutation: "setParameterSpec" } & SetParameterSpec)
  | ({ mutation: "removeParameterSpec" } & RemoveParameterSpec)
  | ({ mutation: "changeStrategy" } & ChangeStrategy)
  | ({ mutation: "changeParameterBinding" } & ChangeParameterBinding)
  | ({ mutation: "removeParameterBinding" } & RemoveParameterBinding)
  | ({ mutation: "changeRuleLayoutPoint" } & ChangeRuleLayoutPoint)
  | ({ mutation: "removeRuleLayoutPoint" } & RemoveRuleLayoutPoint)
  | ({ mutation: "dragRuleNodes" } & DragRuleNodes)
  | ({ mutation: "setRuleLayoutPoints" } & SetRuleLayoutPoints);

type Leaf<P> = [(payload: P, base: RewritingArtifact) => MutationOutcome, (payload: P, base: RewritingArtifact) => RewriteRuleMutation[]];

const LEAVES: { [K in RewriteRuleMutation["mutation"]]: Leaf<Extract<RewriteRuleMutation, { mutation: K }>> } = {
  editWorkingGraph: [diffEditWorkingGraph, inverseEditWorkingGraph],
  createRuleNode: [diffCreateRuleNode, inverseCreateRuleNode],
  changeRuleNode: [diffChangeRuleNode, inverseChangeRuleNode],
  deleteRuleNode: [diffDeleteRuleNode, inverseDeleteRuleNode],
  createRuleEdge: [diffCreateRuleEdge, inverseCreateRuleEdge],
  changeRuleEdge: [diffChangeRuleEdge, inverseChangeRuleEdge],
  deleteRuleEdge: [diffDeleteRuleEdge, inverseDeleteRuleEdge],
  renameRuleVariable: [diffRenameRuleVariable, inverseRenameRuleVariable],
  editCondition: [diffEditCondition, inverseEditCondition],
  setAssignment: [diffSetAssignment, inverseSetAssignment],
  removeAssignment: [diffRemoveAssignment, inverseRemoveAssignment],
  setParameterSpec: [diffSetParameterSpec, inverseSetParameterSpec],
  removeParameterSpec: [diffRemoveParameterSpec, inverseRemoveParameterSpec],
  changeStrategy: [diffChangeStrategy, inverseChangeStrategy],
  changeParameterBinding: [diffChangeParameterBinding, inverseChangeParameterBinding],
  removeParameterBinding: [diffRemoveParameterBinding, inverseRemoveParameterBinding],
  changeRuleLayoutPoint: [diffChangeRuleLayoutPoint, inverseChangeRuleLayoutPoint],
  removeRuleLayoutPoint: [diffRemoveRuleLayoutPoint, inverseRemoveRuleLayoutPoint],
  dragRuleNodes: [diffDragRuleNodes, inverseDragRuleNodes],
  setRuleLayoutPoints: [diffSetRuleLayoutPoints, inverseSetRuleLayoutPoints],
};

const leaf = (mutation: RewriteRuleMutation) => LEAVES[mutation.mutation] as unknown as Leaf<RewriteRuleMutation>;

/** 🎯️ What the mutation does to this base: its status, refusal code and sparse diff. */
export const mutationOutcome = (mutation: RewriteRuleMutation, base: RewritingArtifact): MutationOutcome => leaf(mutation)[0](mutation, base);
/** 🔙️ The mutations that restore this base, to be replayed in reverse order. */
export const mutationInverse = (mutation: RewriteRuleMutation, base: RewritingArtifact): RewriteRuleMutation[] => leaf(mutation)[1](mutation, base);
