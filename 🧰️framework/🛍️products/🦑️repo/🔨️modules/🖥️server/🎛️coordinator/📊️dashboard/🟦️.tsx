// #region 🧲️Header
// 2025 Ueli Saluz <ueli@semio-tech.com>
// AGPL-3.0
// Dashboard landing page for the repo server.
// #endregion 🧲️Header

import * as React from "react";
import { headers } from "next/headers";

const copy = {
  en: { terminal: "Open the dashboard in your terminal", health: "Server status" },
  de: { terminal: "Dashboard im Terminal öffnen", health: "Serverstatus" },
} as const;

type Locale = keyof typeof copy;

function preferredLocale(header: string): Locale | undefined {
  const ranked = header.split(",").map((entry) => {
    const [range, weight] = entry.trim().split(/\s*;\s*q=/i);
    return { language: range.toLowerCase().split("-")[0], weight: weight === undefined ? 1 : Number(weight) };
  });
  const choice = ranked.filter(({ weight }) => weight > 0 && weight <= 1).sort((a, b) => b.weight - a.weight)
    .find(({ language }) => language === "en" || language === "de")?.language;
  return choice === "en" || choice === "de" ? choice : undefined;
}

export default async function DashboardPage({ searchParams }: { searchParams: Promise<{ lang?: string }> }) {
  const { lang } = await searchParams;
  const locale = lang === "en" || lang === "de" ? lang : preferredLocale((await headers()).get("accept-language") ?? "");
  return (
    <main lang={locale}>
      <header>
        <h1>semio · repo</h1>
        <nav aria-label="English · Deutsch">
          {locale !== "en" && <a lang="en" hrefLang="en" href="?lang=en">English</a>}
          {locale !== "de" && <a lang="de" hrefLang="de" href="?lang=de">Deutsch</a>}
        </nav>
      </header>
      {locale && (
        <>
          <p>{copy[locale].terminal}</p>
          <pre><code>repo dashboard</code></pre>
          <a href="/api/v1/health">{copy[locale].health}</a>
        </>
      )}
    </main>
  );
}
