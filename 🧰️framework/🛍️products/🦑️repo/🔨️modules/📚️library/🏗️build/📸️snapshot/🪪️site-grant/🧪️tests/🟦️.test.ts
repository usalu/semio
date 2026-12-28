/** 🪪️ Producer source custody rejects fabricated tokens and keeps exact site selection. */
import {expect,test} from "bun:test";
import {requireSnapshotProducerSourceV1,snapshotSiteSelectionV1} from "../🟦️.ts";
test("fabricated producer source cannot claim custody",()=>{for(const token of [{},null,"source"])expect(()=>requireSnapshotProducerSourceV1({} as any,token,{} as any)).toThrow("Live producer source custody required")});
test("site selection remains exact",()=>{const target="@semio-tech/framework-os-dev:build-local-site-gis-react-release";expect(snapshotSiteSelectionV1(["repo","run",target])).toEqual({target,variant:"gis"});expect(snapshotSiteSelectionV1(["repo","run",target,"unexpected"])).toBeUndefined()});
