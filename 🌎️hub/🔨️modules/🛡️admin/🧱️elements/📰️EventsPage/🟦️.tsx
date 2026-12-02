// #region 🧲️Header
// 💻️ hub/modules/admin/elements/📰️EventsPage/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { Button, Table, uiDataLabel, type TableColumn } from "@semio-tech/ui-react";
import type { DirectoryEvent } from "@semio-tech/framework-os";
import { AdminNote, AdminPage } from "../📄️AdminPage/🟦️.tsx";
import { useAdminLocale, useAdminT } from "../📚️I18n/🟦️.tsx";
import { useAdminSession } from "../🔑️AdminSession/🟦️.tsx";
// #endregion 🔌️Adapters

/** 📰️ Bounded opaque-cursor event pages. */
export function EventsPage(): React.ReactElement {
  const t = useAdminT();
  const { locale } = useAdminLocale();
  const { client } = useAdminSession();
  const [events, setEvents] = React.useState<DirectoryEvent[]>([]);
  const [cursor, setCursor] = React.useState<string>();
  const [request, setRequest] = React.useState<{ cursor?: string }>({});
  const [loading, setLoading] = React.useState(true);
  const [failed, setFailed] = React.useState(false);

  React.useEffect(() => {
    const controller = new AbortController();
    client.events(request.cursor, controller.signal).then((page) => {
      if (controller.signal.aborted) return;
      setEvents((existing) => request.cursor ? [...existing, ...page.rows] : [...page.rows]);
      setCursor(page.nextCursor);
      setFailed(false);
    }).catch(() => {
      if (!controller.signal.aborted) setFailed(true);
    }).finally(() => {
      if (!controller.signal.aborted) setLoading(false);
    });
    return () => controller.abort();
  }, [client, request]);

  const load = () => {
    setLoading(true);
    setRequest({ cursor });
  };

  const columns: TableColumn<DirectoryEvent>[] = [
    { id: "seq", header: "#", accessor: (row) => row.seq, width: "4rem" },
    { id: "kind", header: t("admin.events.kind"), accessor: (row) => row.body.kind },
    { id: "actor", header: t("admin.events.actor"), accessor: (row) => `${row.actor.kind}:${row.actor.id}` },
    { id: "time", header: t("admin.events.time"), accessor: (row) => new Date(row.recordedAtMs).toLocaleString(locale) },
  ];

  return (
    <AdminPage title={t("admin.events.title")} data-slot="admin-events" actions={<Button id={cursor ? "admin-events-load-more" : "admin-events-refresh"} icon={cursor ? "arrow-down" : "rotate-cw"} text={t(cursor ? "admin.events.loadMore" : "admin.events.refresh")} disabled={loading} variant="ghost" onClick={load} />}>
      {failed && <AdminNote role="alert">{t("admin.events.loadError")}</AdminNote>}
      <Table columns={columns} data={events} emptyMessage={uiDataLabel(t("admin.events.empty"))} getRowId={(row) => `event:${row.id}`} />
    </AdminPage>
  );
}
