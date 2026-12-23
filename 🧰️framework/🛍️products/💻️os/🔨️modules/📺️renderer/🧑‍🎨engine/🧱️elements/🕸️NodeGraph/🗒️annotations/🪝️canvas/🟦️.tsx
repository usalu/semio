/** 🪝️ What the flow canvas host adds to itself for comments, frames, templates and displays: the two layers, the palette sections and the context menu rows.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | annotations}.
 */

import { nodeGraphActions, type AppCatalogue, type NodeGraphScene } from "@semio-tech/framework";
import { nodeGraphSelectionActionArgs } from "../../🧰️graph-core/🟦️.ts";
import { uiDataLabel, type ContextMenuItem } from "@semio-tech/ui-react";
import * as React from "../../../⚛️react-port/🟦️.ts";
import type { FlowCatalogueItem, FlowCatalogueSection } from "../../🪄️catalogue-spotlight/🟦️.tsx";
import { DisplayLayer, displayLabel } from "../../📺️displays/🖱️layer/🟦️.tsx";
import { TEMPLATE_ITEM_KIND, templateOperation, templateSection } from "../../📋️templates/🟦️.ts";
import { createOperation, newAnnotation, nodeBoxes, parseAnnotations, type AnnotationKind, type AnnotationOperation, type Camera, type Size } from "../🟦️.ts";
import { AnnotationLayer, annotationLabels, annotationToken, type AnnotationEditRequest } from "../🖱️layer/🟦️.tsx";

const NO_NODES: NonNullable<NodeGraphScene["nodes"]> = [];
const KINDS: readonly AnnotationKind[] = ["canvasComment", "canvasFrame"];

export type CanvasAdditionsInput = {
  readonly scene: NodeGraphScene;
  readonly catalogue: AppCatalogue | undefined;
  readonly language: string;
  readonly camera: Camera;
  readonly size: Size;
  readonly editable: boolean;
  readonly dispatch: (action: string, args?: Record<string, unknown>) => void;
  readonly onWheel: (event: React.WheelEvent<HTMLElement>) => void;
};

export function useCanvasAdditions({ scene, catalogue, language, camera, size, editable, dispatch, onWheel }: CanvasAdditionsInput) {
  const [request, setRequest] = React.useState<AnnotationEditRequest | null>(null);
  const onRequested = React.useCallback(() => setRequest(null), []);
  const nodes = scene.nodes ?? NO_NODES;
  const labels = annotationLabels(language);
  const edit = React.useCallback((operations: readonly AnnotationOperation[]) => dispatch(nodeGraphActions.edit, { operations }), [dispatch]);
  const create = (kind: AnnotationKind, at: { readonly x: number; readonly y: number }, selection: readonly string[]) => {
    setRequest({ kind, known: new Set(parseAnnotations(scene.capabilitiesJson).map((annotation) => annotation.id)) });
    edit([createOperation(newAnnotation(kind, at, nodeBoxes(nodes.filter((node) => selection.includes(node.id))), labels.text(kind === "canvasFrame" ? "frame" : "comment"), annotationToken()))]);
  };
  const clipboard = React.useMemo(() => {
    const domain = scene.interactionDomain;
    if (!domain) return undefined;
    return (verb: "copy" | "cut", ids: readonly string[]) => {
      dispatch("interactionSelect", nodeGraphSelectionActionArgs(domain, { nodeIds: ids }));
      dispatch(verb);
    };
  }, [dispatch, scene.interactionDomain]);
  const addLabel = (kind: AnnotationKind) => labels.text(kind === "canvasFrame" ? "addFrame" : "addComment");

  const sections: readonly FlowCatalogueSection[] = !editable ? [] : [
    { id: "annotations", title: labels.text("list"), items: KINDS.map((kind) => ({ kind, name: addLabel(kind), abbreviation: "", icon: kind === "canvasFrame" ? "emoji:🖼️" : "emoji:💬️", summary: "" })) },
    ...[templateSection(catalogue, language, displayLabel("templates", language))].filter((section) => section !== null),
  ];

  return {
    sections,
    owns: (item: FlowCatalogueItem): boolean => item.kind === TEMPLATE_ITEM_KIND || (KINDS as readonly string[]).includes(item.kind),
    commit: (item: FlowCatalogueItem, at: { readonly x: number; readonly y: number }) => {
      if (item.kind !== TEMPLATE_ITEM_KIND) return create(item.kind as AnnotationKind, at, scene.selection ?? []);
      const row = templateOperation(catalogue, item.action ?? "", at);
      if (row) dispatch(nodeGraphActions.edit, { operations: [row] });
    },
    menuItems: (screen: { readonly x: number; readonly y: number }, selection: readonly string[]): ContextMenuItem[] =>
      (editable ? KINDS : []).map((kind) => ({
        id: `nodeGraph.${kind}`,
        label: uiDataLabel(addLabel(kind)),
        onSelect: () => create(kind, { x: (screen.x - size.w / 2) / camera.zoom + camera.x, y: (screen.y - size.h / 2) / camera.zoom + camera.y }, selection),
      })),
    layers: (
      <>
        <AnnotationLayer capabilitiesJson={scene.capabilitiesJson} nodes={nodes} selection={scene.selection ?? []} camera={camera} size={size} editable={editable} language={language} request={request} onRequested={onRequested} onEdit={edit} onClipboard={clipboard} onWheel={onWheel} />
        <DisplayLayer catalogue={catalogue} nodes={nodes} hostSnapshotJson={scene.hostSnapshotJson} evalJson={scene.evalJson} camera={camera} size={size} language={language} />
      </>
    ),
  };
}
