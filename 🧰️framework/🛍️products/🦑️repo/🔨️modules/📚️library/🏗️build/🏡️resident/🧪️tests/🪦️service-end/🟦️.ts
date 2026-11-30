/** 🪦️ Contract: a plan request names why its service ended: a hand-over or a new settled implementation is a replacement, a warden cancel is named with the warden's own bilingual line, anything else is an unexplained loss with its exit record; a tree whose service files are merely being edited (settled implementation unchanged) is never a replacement, and the progress text says which of the three it was.
 * @see ../../🚪️client/🪦️service-end/🟨️.mjs, ../../🚪️client/🛰️plan/🟨️.mjs */
import {expect,test} from "bun:test";
import {serviceEndCauseV1,serviceEndMessageV1} from "../../🚪️client/🪦️service-end/🟨️.mjs";

const warden={en:"warden: bun-eval pid 7 (x, 300 MB) runs without a capacity grant.",de:"Wächter: bun-eval pid 7 läuft ohne Kapazitätszusage."};

test("the cause is a replacement only for a hand-over or a changed settled implementation, a warden cancel names the warden, the rest is a loss",()=>{
 expect(serviceEndCauseV1({reason:"handover",connected:"a",settled:"a"}).kind).toBe("replaced");
 expect(serviceEndCauseV1({reason:"lost",connected:"a",settled:"b"})).toEqual({kind:"replaced",next:"b"});
 expect(serviceEndCauseV1({reason:"lost",connected:"a",settled:"a",warden}).kind,"edited tree, same settled implementation: not a replacement").toBe("warden");
 expect(serviceEndCauseV1({reason:"lost",connected:"a",settled:"b",warden}).kind,"a warden cancel wins over a moved settled implementation").toBe("warden");
 expect(serviceEndCauseV1({reason:"lost",connected:"a",settled:"a",exit:"the service exited: stop:cancelled"})).toMatchObject({kind:"lost",detail:{en:"the service exited: stop:cancelled"}});
 expect(serviceEndCauseV1({reason:"silent",connected:"a"}).kind).toBe("lost");
});

test("the progress text of each cause is bilingual and names the real cause, never the follow of a replacement for a kill",()=>{
 const killed=serviceEndMessageV1(serviceEndCauseV1({reason:"lost",connected:"a",settled:"a",warden}),{count:2,limit:5});
 expect(killed.en).toContain("The host warden cancelled the graph service: "+warden.en);expect(killed.en).toContain("restart 2 of 5");expect(killed.en).not.toContain("replaced");
 expect(killed.de).toContain("Der Host-Wächter hat den Graphdienst abgebrochen: "+warden.de);
 const replaced=serviceEndMessageV1(serviceEndCauseV1({reason:"lost",connected:"a",settled:"b".repeat(64)}),{count:1,limit:64});
 expect(replaced.en).toContain("settled implementation bbbbbbbbbbbb");expect(replaced.en).toContain("follow 1 of 64");expect(replaced.de).toContain("Folge 1 von 64");
 const lost=serviceEndMessageV1(serviceEndCauseV1({reason:"lost",connected:"a",settled:"a",exit:"process died from SIGTERM"}),{count:1,limit:5});
 expect(lost.en).toContain("without a replacement and without a warden cancel (process died from SIGTERM)");expect(lost.de).toContain("ohne Ersatz");
});
