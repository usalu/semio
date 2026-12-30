import React from "react";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { operationTasksV1, TaskManagerTasksPanel } from "../../../../../../../\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f4fa}\uFE0Frenderer/\u{1f9d1}\u200D\u{1f3a8}engine/\u{1f9f1}\uFE0Felements/\u{1f9f5}\uFE0FTaskManager/\u{1f7e6}\uFE0F.tsx";
afterEach(cleanup);
it("preserves a keyboard destination when the cancelled export row retires",()=>{
 const calls=vi.fn(),controls={onCancel:calls,onSuspend:()=>{},onResume:()=>{}};
 const make=(id:string)=>({id,actionId:"saveDownload",title:id,owner:"note",startedAtMs:1,cancelling:false});
 const first=make("export-a"),second=make("export-b");
 const view=render(<TaskManagerTasksPanel tasks={operationTasksV1([first,second])} controls={controls}/>);
 const buttons=()=>[...view.container.querySelectorAll<HTMLButtonElement>("[data-semio-task-manager-cancel]")];
 const pressed=buttons()[0]!;pressed.focus();expect(document.activeElement).toBe(pressed);
 fireEvent.click(pressed);expect(calls).toHaveBeenCalledTimes(1);
 view.rerender(<TaskManagerTasksPanel tasks={operationTasksV1([second])} controls={controls}/>);
 expect(document.activeElement,"retiring the focused task must leave focus in the task list").toBe(buttons()[0]);
});

it("moves focused cancelling control to a remaining task",()=>{
 const controls={onCancel:()=>{},onSuspend:()=>{},onResume:()=>{}};
 const first={id:"one",actionId:"saveDownload",title:"one",owner:"note",startedAtMs:1,cancelling:false},second={...first,id:"two",title:"two"};
 const view=render(<TaskManagerTasksPanel tasks={operationTasksV1([first,second])} controls={controls}/>);
 const buttons=()=>[...view.container.querySelectorAll<HTMLButtonElement>("[data-semio-task-manager-cancel]")];buttons()[0]!.focus();
 view.rerender(<TaskManagerTasksPanel tasks={operationTasksV1([{...first,cancelling:true},second])} controls={controls}/>);
 expect(document.activeElement).toBe(buttons()[1]);
});
it("places focus on the named task list when the last row retires",()=>{
 const controls={onCancel:()=>{},onSuspend:()=>{},onResume:()=>{}},task={id:"one",actionId:"saveDownload",title:"one",owner:"note",startedAtMs:1,cancelling:false};
 const view=render(<TaskManagerTasksPanel tasks={operationTasksV1([task])} controls={controls}/>);
 view.container.querySelector<HTMLButtonElement>("[data-semio-task-manager-cancel]")!.focus();
 view.rerender(<TaskManagerTasksPanel tasks={[]} controls={controls}/>);
 expect(document.activeElement).toBe(view.container.querySelector("[data-semio-task-manager-tasks]"));
});
it("does not steal focus moved outside before task retirement",()=>{
 const controls={onCancel:()=>{},onSuspend:()=>{},onResume:()=>{}},task={id:"one",actionId:"saveDownload",title:"one",owner:"note",startedAtMs:1,cancelling:false};
 const view=render(<><button data-outside="">Outside</button><TaskManagerTasksPanel tasks={operationTasksV1([task])} controls={controls}/></>);
 view.container.querySelector<HTMLButtonElement>("[data-semio-task-manager-cancel]")!.focus();const outside=view.container.querySelector<HTMLButtonElement>("[data-outside]")!;outside.focus();
 view.rerender(<><button data-outside="">Outside</button><TaskManagerTasksPanel tasks={[]} controls={controls}/></>);
 expect(document.activeElement).toBe(outside);
});
