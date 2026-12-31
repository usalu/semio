import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json";
import { siteStorageDefinesV1 } from "../../../../🚚️distribution/🐚️shell-environment/🟦️.ts";

test("static local-storage sites emit the browser store and its reserved location together", () => {
  const db = new Database(":memory:");
  try {
    const policy = db.query<{ browser: number; directory: string }, [string, string, number, string]>(`
      select (?1='build' and ?2='1' and ?3=1) browser,
        case when ?1='build' and ?2='1' and ?3=1 then '/@browser'
          when ?4 != '' then ?4 when ?2='1' then '/semio' else '' end directory
    `);
    for (const row of fixture) {
      expect(policy.get(row.command, row.staticSite, Number(row.localStorage), row.folder))
        .toEqual({ browser: Number(row.browser), directory: row.directory });
      const defines = siteStorageDefinesV1(row.command, { staticLocalStorage: row.localStorage }, { SEMIO_STATIC_SITE: row.staticSite, S_DATA_DIR: row.folder });
      expect(defines).toEqual({
        "import.meta.env.VITE_S_DATA_DIR": JSON.stringify(row.directory),
        ...(row.browser ? { "import.meta.env.VITE_S_BROWSER_STORE": JSON.stringify("1") } : {}),
      });
    }
  } finally {
    db.close();
  }
});
