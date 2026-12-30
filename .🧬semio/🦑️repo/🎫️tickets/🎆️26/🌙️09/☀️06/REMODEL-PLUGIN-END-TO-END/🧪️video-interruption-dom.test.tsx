import * as React from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { TransientNotice } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🍞️transient-notice/🟦️.tsx";
import { mediaImportNoticeSeverityV1, mediaImportNoticeTextV1, type MediaImportNoticeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/📣️notices/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🧪️tests/🔣️.json";

afterEach(cleanup);
for (const locale of ["en", "de"] as const) it(`announces interrupted video in ${locale}`, () => {
  const row = fixture.notices.find(item => item.notice.code === "interrupted")!;
  const notice = row.notice as MediaImportNoticeV1;
  const message = mediaImportNoticeTextV1(notice, locale);
  render(<TransientNotice notice={{ id: 1, message, kind: mediaImportNoticeSeverityV1(notice), code: "media-import.interrupted" }} closeLabel={locale === "de" ? "Schließen" : "Close"} onClose={() => {}} />);
  const alert = screen.getByRole("alert");
  expect(alert.textContent).toContain(row[locale]);
  expect(alert.getAttribute("aria-live")).toBe("assertive");
  expect(screen.getByRole("button", { name: `${locale === "de" ? "Schließen" : "Close"}: ${row[locale]}` })).toBeTruthy();
});
