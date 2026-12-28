import {expect,test} from "bun:test";
import {activeToolForModeV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/mode-tools.ts";
import {contributionFailureNoticeV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/notice.ts";
import fixture from "./shell-leaves.json" with {type:"json"};

test("active tools remain only in the destination mode",()=>{for(const row of fixture.tools)expect(activeToolForModeV1(fixture.modes,row.mode,row.active)).toEqual(row.expected)});
test("current contribution failures retain guest identity and locale",()=>{for(const row of fixture.notices)expect(contributionFailureNoticeV1(row.status==="failed"?{status:"failed",reason:row.reason}:{status:"unchanged"},row.current,row.locale,row.fault)).toEqual(row.expected)});
