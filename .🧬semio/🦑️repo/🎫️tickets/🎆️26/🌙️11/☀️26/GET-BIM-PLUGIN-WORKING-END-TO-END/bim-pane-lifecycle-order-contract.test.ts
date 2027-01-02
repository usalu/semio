import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import contract from "./bim-pane-lifecycle-order-contract.json";
test("selected routes have no authenticated lifecycle terminal",()=>{
 const dir=new URL("./🗑️generated/bim-pane-disabled-boundary-source-early-successor/",import.meta.url),raw=readFileSync(new URL("review.json",dir));expect(Bun.SHA256.hash(raw,"hex")).toBe("bbe4ba8dcbe6ca66e41ac9a080b0dce5151bd6bc4788ff2adae13afc1b72e668");const rows=JSON.parse(raw.toString()).changes;
 const source=(suffix:string)=>{const row=rows.find((x:{path:string})=>x.path.endsWith(suffix));expect(row,suffix).toBeDefined();const bytes=readFileSync(new URL(row.after,dir));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);return bytes.toString()};
 const lane=source("🛤️poll-lanes/pane-lifecycle.ts"),settlement=source("🗃️state/pane-lifecycle-settlement.ts"),owner=source("🗃️state/pane-lifecycle-owner.ts"),bridge=source("🧬️wit-bridge/🪢️bridge/🦀️.rs");
 expect(lane).toContain("const PANE_LIFECYCLE_POLL_ENABLED = false;");expect(lane).toContain("assertBound(owner,selected)");expect(lane).toContain("terminal=readPaneLifecycleTerminal(value,input)");
 expect(settlement).toContain("entry.state !== \"done\" || !successor(entry.input,input)");expect(settlement).toContain("await wait(this.drain(this.child,input,signal),signal)");expect(owner).toContain("this.session.capturePaneLifecycleOwner(child,mount,transition)");
 expect(bridge).toContain("pane lifecycle poll ingress disabled");expect(bridge).toContain("pane_lifecycle_outcome: None");expect(bridge).toContain("W::PanePollLifecycle(_) => unreachable!");
 expect(contract.terminal.fencedIsTerminal).toBe(false);expect(contract.terminal.appliedRequires).toContain("sameOwnerPublicationCensusDrained");
});
test("proposed ordered predecessor contract rejects forged successors",()=>{using db=new Database(":memory:");const q=db.query("SELECT (?5 = ?2+1 AND ((?1=1 AND ?4=2 AND ?6=?3) OR (?1=2 AND ?4=1 AND ?6>?3 AND ?6=?5))) AS valid");for(const [name,...args] of contract.vectors as [string,...number[]][])expect((q.get(...args.slice(0,6)) as {valid:number}).valid,name).toBe(args[6]);});
