import {expect,test} from "bun:test";
import {remoteExecutionRegistrationCeilingMillisecondsV1} from "../🟦️.ts";
import {readRemoteCachePolicyV1} from "../../../🌐️remote-cache/🟦️.ts";

test("a scheduler that is away is asked every five seconds at most, one that refused the credential every ten minutes at most",()=>{
 expect(remoteExecutionRegistrationCeilingMillisecondsV1("fetch failed")).toBe(5000);
 expect(remoteExecutionRegistrationCeilingMillisecondsV1("Scheduler answered 503: Busy")).toBe(5000);
 expect(remoteExecutionRegistrationCeilingMillisecondsV1("Scheduler answered 401: Unauthorized")).toBe(readRemoteCachePolicyV1().refusal.holdMaximumMilliseconds);
 expect(remoteExecutionRegistrationCeilingMillisecondsV1("Scheduler answered 403: Forbidden",60000)).toBe(60000);
});
