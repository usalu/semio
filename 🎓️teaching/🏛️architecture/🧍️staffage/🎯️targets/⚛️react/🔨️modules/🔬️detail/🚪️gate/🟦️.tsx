/** 🚪️ Keeps the passive asset preview separate from the full viewer and inspector. */
import { useEffect, useMemo, useRef, useState, type ReactElement } from "react";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Button, Cell, Notice, PageFrame } from "../../🪟️chrome/🟦️.tsx";
import type { PaneView } from "../../🥞️levels/🟦️.tsx";
import { RowFacts } from "../../🗃️browse/🟦️.tsx";
import { RowPreview } from "../../🖼️previews/🟦️.tsx";
import type { Row } from "../../🔎️search/🟦️.ts";
import { useAddress } from "../../🗺️routing/🟦️.ts";
import { requirePreloadRecovery } from "../../⚡️intent-preload/🟦️.ts";
import { readAssetDetail, warmAssetDetail } from "../🪶️load/🟦️.ts";

/** 🔭️ Renders the passive preview until the selected asset's full page is ready. */
export function AssetPage({ row, view }: { readonly row: Row; readonly view: PaneView }): ReactElement {
  const { route, params } = useAddress();
  return view.opened && route.page === "asset" && route.asset === row.entry.id ? <AssetEditor row={row} params={params} /> : <AssetPreview row={row} />;
}

function AssetEditor({ row, params }: { readonly row: Row; readonly params: URLSearchParams }): ReactElement {
  const { catalog, language, t } = useArchive();
  const [detail, setDetail] = useState(readAssetDetail);
  const [failed, setFailed] = useState(false);
  const [cancelled, setCancelled] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const assetRequest = useRef<AbortController | null>(null);
  const Detail = detail ?? readAssetDetail();
  useEffect(() => {
    if (cancelled) return;
    const request = new AbortController();
    assetRequest.current = request;
    void catalog.loadAsset(row.entry, request.signal);
    return () => request.abort();
  }, [catalog, row.entry, cancelled, attempt]);
  useEffect(() => {
    if (Detail !== undefined || failed) return;
    let active = true;
    void warmAssetDetail().then((component) => {
      if (active) setDetail(() => component);
    }, (error: unknown) => {
      if (!active) return;
      requirePreloadRecovery(error);
      setFailed(true);
    });
    return () => { active = false; };
  }, [Detail, failed]);
  const cancel = (): void => { assetRequest.current?.abort(); setCancelled(true); };
  const retry = (): void => { setCancelled(false); setAttempt((value) => value + 1); };
  if (Detail !== undefined) return <Detail row={row} params={params} cancelled={cancelled} cancel={cancel} retry={retry} />;
  return (
    <PageFrame page={`asset:${row.entry.id}`} title={row.entry.title[language]} lede={row.entry.distinction[language]}>
      {failed ? <Notice kind="error" title={t("state.workspaceFailed.title")} actions={<Button onClick={() => setFailed(false)}>{t("action.retry")}</Button>} />
        : cancelled ? <Notice kind="info" compact title={t("state.cancelled.title")} actions={<Button onClick={retry}>{t("action.retry")}</Button>} />
          : <Notice kind="loading" title={t("state.loading.title")} actions={row.status === "pending" ? <Button onClick={cancel}>{t("action.cancel")}</Button> : undefined} />}
    </PageFrame>
  );
}

function AssetPreview({ row }: { readonly row: Row }): ReactElement {
  const { language } = useArchive();
  const pose = row.asset?.presentation.defaultPose;
  const query = useMemo(() => pose === undefined ? undefined : { kind: "pose", pose } as const, [pose]);
  return (
    <PageFrame page={`asset:${row.entry.id}`} title={row.entry.title[language]} lede={row.asset?.summary[language] ?? row.entry.distinction[language]}>
      <Cell className="items-center"><RowFacts row={row} /></Cell>
      <Cell className="h-[clamp(12rem,35vh,24rem)]"><RowPreview row={row} viewpoint="elevation" {...(query === undefined ? {} : { query })} compact /></Cell>
    </PageFrame>
  );
}
