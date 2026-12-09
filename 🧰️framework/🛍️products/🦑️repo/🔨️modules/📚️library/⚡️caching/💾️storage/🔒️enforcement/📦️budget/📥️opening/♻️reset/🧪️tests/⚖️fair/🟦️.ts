/** ⚖️ Contract: a retirement that the host pressure demands takes its exclusive turn fair (closing the queue for later readers), background maintenance yields, and the queue order confirms the difference: a later reader passes a yielding writer and waits behind a fair one. */
import {expect,test} from "bun:test";
import {queueMayProceedV1,writerPreferenceForResourceV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/⚖️fairness/🟦️.ts";
import order from "../../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json" with {type:"json"};
import {repositoryResetMaintenanceRequestV1} from "../../🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

test("the exclusive turn of a retirement is fair under pressure and yielding in the background",()=>{
 for(const row of corpus.requests)expect(repositoryResetMaintenanceRequestV1(row.existingOnly,row.fair),row.name).toEqual(row.request as ReturnType<typeof repositoryResetMaintenanceRequestV1>);
});
test("the image lease queue lets a later reader pass a yielding writer and holds it behind a fair one",()=>{
 const preference=writerPreferenceForResourceV1(order.fairness,"native-fixed-image:/x"),reader={pid:1,mode:"shared",sharedCohort:true,yielding:false,holdsShared:false} as const;
 for(const row of corpus.queue)expect(queueMayProceedV1(reader,[{pid:2,mode:"exclusive",sharedCohort:false,yielding:row.writer.yielding,arrivedAtMs:0}],1e9,preference),row.name).toBe(row.readerMayProceed);
});
