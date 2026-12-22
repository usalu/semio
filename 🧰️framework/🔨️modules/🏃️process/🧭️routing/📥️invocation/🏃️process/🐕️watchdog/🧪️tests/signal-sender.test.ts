import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./signal-sender.json";
import schema from "../🧬️schema/🔣️.json";
import {scriptProcessSignalSenderNoticeV1} from "../🟦️.ts";

const notices = schema.definitions.Notice.const;
test("signal diagnostics keep parent identity separate from sender attribution", () => {
 const database = new Database(":memory:");
 try {
  const substitute = database.query("SELECT replace(replace(replace(replace(replace(?1, '{signal}', ?2), '{pid}', ?3), '{ppid}', ?4), '{sender}', ?5), '{parent}', ?6) AS text");
  for (const {facts, notice, en, de} of fixture) {
   const templates = notices[notice as keyof typeof notices];
   const oracle = (["en", "de"] as const).map(language => {
    const {signal, pid, ppid, journal, parent} = facts;
    return (substitute.get(templates[language], signal, pid, ppid, journal ?? "", parent ?? "") as {text:string}).text;
   });
   expect(oracle).toEqual([en, de]);
   expect(scriptProcessSignalSenderNoticeV1(facts, ["en", "de"])).toBe(`${en}\n${de}\n`);
  }
 } finally {
  database.close();
 }
});
