import {describe,expect,it} from "vitest";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import {startupRecallCandidateV1,watchStartupRecallV1} from "../../🟦️.ts";

describe("startup recall", () => {
  it("uses valid neutral cases and exact owner and path", () => {
    expect(new Ajv().validate({type:"array",items:{type:"object",required:["name","locked","edited","open","match"]}},fixture.cases)).toBe(true);
    for (const row of fixture.cases) expect(Boolean(startupRecallCandidateV1(fixture.last,[fixture.document] as never,"energy","editor",row))).toBe(row.match);
    expect(startupRecallCandidateV1({...fixture.last,path:"other"},[fixture.document] as never,"energy","editor",fixture.cases[0]!)).toBeNull();
    expect(startupRecallCandidateV1(fixture.last,[fixture.document] as never,"other","editor",fixture.cases[0]!)).toBeNull();
    expect(startupRecallCandidateV1(fixture.last,[fixture.document,fixture.document] as never,"energy","editor",fixture.cases[0]!)).toBeNull();
  });
  it.each(["pointerdown","keydown","drop"])("cancels a pending load on %s", async event => {
    const input = new EventTarget(), controller = new AbortController(), stop = watchStartupRecallV1(input,controller);
    let release!: () => void;
    const load = new Promise<void>(resolve => {release = resolve;});
    const publish = load.then(() => !controller.signal.aborted);
    input.dispatchEvent(new Event(event)); release();
    expect(await publish).toBe(false); stop();
  });
});
