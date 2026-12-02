import React from "react";
import { createRoot } from "react-dom/client";
import { SharedBorderRow, SharedBorderRowLabel } from "shared-elements/🪢️SharedBorderRow/🟦️.tsx";
import { Button } from "shared-elements/🔘️Button/🟦️.tsx";
import { Navbar } from "shared-elements/🔝️Navbar/🟦️.tsx";
import { Dialog, DialogContent, DialogTitle } from "shared-elements/💬️Dialog/🟦️.tsx";
import { Popover, PopoverTrigger, PopoverContent } from "shared-elements/🗨️Popover/🟦️.tsx";
const action = (label: string, width: number) => <button style={{width}}>{label}</button>;
function Preview() {
  const [dialog, open] = React.useState(false);
  return <><Navbar showFullscreenToggle={false} items={[
    {content: action("Kit", 110)}, {content: null, className: "flex-1"},
    {content: action("Settings", 100)},
    {centered:true, content:action("Representation",120)}, {centered:true, content:action("Viewpoint",110)}
  ]} />
  <SharedBorderRow style={{maxWidth:280}}><SharedBorderRowLabel htmlFor="representation">Darstellungseinstellungen auswählen</SharedBorderRowLabel><input id="representation" style={{minWidth:0}} /></SharedBorderRow>
  <Button icon="check" text="Save">Save</Button>
  <button onClick={()=>open(true)}>Dialog</button>
  <Dialog open={dialog} onOpenChange={open}><DialogContent><DialogTitle>Settings</DialogTitle>
    {Array.from({length:36},(_,index)=><p key={index} style={{padding:8}}>Rendering preference {index+1}</p>)}
    <button onClick={()=>open(false)}>Accept</button></DialogContent></Dialog>
  <Popover><PopoverTrigger>Popover</PopoverTrigger><PopoverContent style={{width:700}}>
    {Array.from({length:45},(_,index)=><button key={index} style={{flexShrink:0,height:28}}>Option {index+1}</button>)}
  </PopoverContent></Popover>
  </>;
}
createRoot(document.getElementById("app")!).render(<Preview/>);
