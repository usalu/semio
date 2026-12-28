/** 🚪️ Loads a workspace when its pane opens or the reader signals intent. */
import { useEffect, useState, type ComponentType, type ReactElement } from "react";
import { requirePreloadRecovery } from "../../⚡️intent-preload/🟦️.ts";
import type { PaneView } from "../../🥞️levels/🟦️.tsx";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Button, Notice } from "../../🪟️chrome/🟦️.tsx";

type Workspace = ComponentType<{ readonly view: PaneView }>;

const sources = {
  collections: () => import("../../⭐️collections/🟦️.tsx").then(({ CollectionsPage }) => CollectionsPage),
  compare: () => import("../../⚖️compare/🟦️.tsx").then(({ ComparePage }) => ComparePage),
  playground: () => import("../../🧪️playground/🟦️.tsx").then(({ PlaygroundPage }) => PlaygroundPage),
} satisfies Record<string, () => Promise<Workspace>>;

/** 🗂️ The independently loaded workspaces. */
export type WorkspaceId = keyof typeof sources;

const pending = new Map<WorkspaceId, Promise<Workspace>>();
const loaded = new Map<WorkspaceId, Workspace>();

/** 🔎️ Whether a route names an independently loaded workspace. */
export const isWorkspace = (id: string): id is WorkspaceId => Object.hasOwn(sources, id);

/** 🪶️ Prepares a workspace's code without mounting it. */
export function warmWorkspace(id: WorkspaceId): Promise<Workspace> {
  const existing = pending.get(id);
  if (existing !== undefined) return existing;
  const request = sources[id]().then((page) => {
    loaded.set(id, page);
    return page;
  }, (error: unknown) => {
    pending.delete(id);
    throw error;
  });
  pending.set(id, request);
  return request;
}

/** 🧩️ Mounts the workspace after loading it and retains an already opened pane. */
export function WorkspacePane({ id, view }: { readonly id: WorkspaceId; readonly view: PaneView }): ReactElement | null {
  const { t } = useArchive();
  const [page, setPage] = useState<{ readonly id: WorkspaceId; readonly component: Workspace } | null>(null);
  const [failure, setFailure] = useState<WorkspaceId | null>(null);
  const active = view.opened || view.revealed;
  const WorkspacePage = page?.id === id ? page.component : loaded.get(id);
  useEffect(() => {
    if (!active || WorkspacePage !== undefined || failure === id) return;
    let current = true;
    void warmWorkspace(id).then((component) => {
      if (current) setPage({ id, component });
    }, (error: unknown) => {
      if (!current) return;
      requirePreloadRecovery(error);
      setFailure(id);
    });
    return () => { current = false; };
  }, [active, WorkspacePage, failure, id]);
  if (WorkspacePage !== undefined) return <WorkspacePage view={view} />;
  if (!active) return null;
  if (failure === id) return <Notice kind="error" title={t("state.workspaceFailed.title")} actions={<Button onClick={() => setFailure(null)}>{t("action.retry")}</Button>} />;
  return <Notice kind="loading" title={t("state.loading.title")} />;
}
