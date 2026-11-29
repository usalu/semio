/** 🌐 Compose the teaching hierarchy with the actual shared semio layered UI. */
import React from "react";
import {createRoot} from "react-dom/client";
import {flushSync,createPortal} from "react-dom";
import {WindowChrome,windowChromeTitleChipClass,measureWindowFrameMetrics} from "@presentation/window";
import {createWindowFrameGeometry} from "@presentation/frame";
import {LayeredOverview} from "@presentation/layered";
import {OverviewCard,OverviewCardOpenChip} from "@presentation/card";
import {Navbar,SemioLogo,navbarFillItem} from "@presentation/navbar";
import {Footer} from "@presentation/footer";
import {Tree} from "@presentation/tree";
import {Popover,PopoverTrigger,PopoverContent} from "@presentation/popover";
import {interactiveActiveFillClass} from "@presentation/interaction";
import {windowChromeControlButtonClass} from "@presentation/controls";
import {presentationBordersSettled,presentationWindowSettled,requestCameraRemeasure} from "./🟦️settled.ts";

let config:any;
const root=createRoot(document.getElementById("root")!);
const item=(content:React.ReactNode)=>({content});
const label=(value:string)=><span className="text-xs leading-none">{value}</span>;
const words={en:{courses:"Courses",topics:"Topics",clips:"Clips",chapters:"Chapters",watch:"Watch",empty:"No videos available yet.",waiting:"Loading",failed:"Unable to load",restore:"Restore"},de:{courses:"Kurse",topics:"Themen",clips:"Clips",chapters:"Kapitel",watch:"Ansehen",empty:"Noch keine Videos verfügbar.",waiting:"Laden",failed:"Laden fehlgeschlagen",restore:"Wiederherstellen"}};
const text=()=>({...words[config.language as "en"|"de"],...Object.fromEntries(["courses","topics","clips","chapters","empty","overview"].map(key=>[key,config.contract.labels[key][config.language]])),watch:config.contract.labels.view[config.language]});
const title=(entry:any)=>entry.title[config.language];
function Icon({name}:{name:string}) {return <span data-presentation-icon={name} aria-hidden="true" style={{display:"contents"}} dangerouslySetInnerHTML={{__html:config.icons[name]}}/>}
function Poster({entry}:{entry:any}) {
  if(entry.poster===null)return <span data-presentation-empty-card={entry.id} className="flex h-full w-full items-center justify-center text-sm text-muted-foreground">{text().empty}</span>;
  const source=config.contract.posters?.[entry.poster];
  if(!source)throw Error("Missing poster image for "+entry.id+" ("+entry.poster+")");
  return <img data-presentation-poster={entry.poster} src={source} alt="" draggable={false} style={{display:"block",width:"100%",height:"100%",objectFit:"contain"}}/>;
}
const band=()=>{const {y,height}=config.contract.canvas;return {top:y,height,footerTop:y+height}};
const posterMaxHeight=(rows:number)=>Math.max(96,band().height/rows-114);
function VideoPane({entry,frame,onClose}:{entry:any;frame:any;onClose:()=>void}) {
  const [pressed,setPressed]=React.useState(false),active=Boolean(frame.cursor?.pressed&&pressed),media=frame.media.find((value:any)=>value.id===entry.id),rect=config.contract.focus.rect;
  return <WindowChrome level="window" bodySurfaceFill="surface" active stackDataAttrs={{"id":entry.id,"data-presentation-window":entry.id}} style={{position:"absolute",left:rect.x,top:rect.y-config.contract.canvas.y,width:rect.width,height:rect.height}}
    titleChips={<div data-presentation-title-chip={entry.id} className={windowChromeTitleChipClass+(active?" "+interactiveActiveFillClass:"")} style={{paddingBlock:0}}><span id={entry.id+":tab"} className="min-w-0 truncate" title={title(entry)}>{title(entry)}</span><button id={entry.id+":fullscreen"} data-slot="fullscreen" type="button" aria-label={text().restore} data-shared-border-frame="" data-shared-border-edges="" className={windowChromeControlButtonClass+" shrink-0 outline-none"} onClick={onClose} onPointerDown={()=>setPressed(true)} onPointerUp={()=>setPressed(false)} onPointerCancel={()=>setPressed(false)}><Icon name="minimize-2"/></button></div>}
    body={<div data-presentation-body={entry.id} style={{position:"absolute",inset:0,pointerEvents:"none"}}>{media?.body_image?<img src={media.body_image} alt="" style={{width:"100%",height:"100%",objectFit:"contain",opacity:media.body_opacity??1}}/>:<Poster entry={entry}/>}</div>}/>;
}
function Overview({entries,level,gridLabel,opened,revealed,pressed,interactive,camera,onCamera,onOpen,onReveal,renderPane}:any) {
  const cells=Object.fromEntries(entries.map((entry:any)=>[entry.id,entry.cell])),panes=entries.map((entry:any)=>({id:entry.id,label:title(entry),render:(state:any)=>renderPane(entry,state)}));
  const columns=Math.max(1,...entries.map((entry:any)=>entry.cell.column+1)),rows=Math.max(1,...entries.map((entry:any)=>entry.cell.row+1));const maxHeight=posterMaxHeight(rows);
  return <div data-presentation-level={level} className="relative h-full min-h-0 w-full"><LayeredOverview panes={panes} cells={cells} mode="strip" pan="pointer" reducedMotion="always" routing="none" interactive={interactive} openedId={opened} revealedId={revealed} pressed={pressed} revealedBy="pointer" camera={camera} onCameraChange={onCamera} onOpenedIdChange={onOpen} onRevealedIdChange={onReveal}
    lifecycle={{budget:entries.length,warmStartMs:0,warmIntervalMs:0}} overlayClassName="course-home-grid" overlayStyle={{"--course-home-columns":`repeat(${columns}, minmax(0, 1fr))`,"--course-home-rows":`repeat(${rows}, minmax(min(10rem, 100%), 1fr))`} as React.CSSProperties}
    labels={{grid:gridLabel,waiting:pane=>text().waiting+" "+pane.label,failed:pane=>text().failed+" "+pane.label,neighbour:pane=>pane.label}}
    renderCard={(pane,card)=>{const entry=entries.find((value:any)=>value.id===pane.id);return <div className="course-home-cell" style={{gridColumn:entry.cell.column+1,gridRow:entry.cell.row+1}}><div className="course-home-card"><OverviewCard as="button" slot="course-card" title={pane.label} titleAdornment={<span data-presentation-card-fullscreen={entry.id} data-layered-zoom="" className="inline-flex self-stretch items-center"><Icon name="maximize-2"/></span>} icon={entry.icon?<span aria-hidden="true">{entry.icon}</span>:null} onClick={card.open} data={{"data-presentation-card":entry.id}}
      footerRight={<OverviewCardOpenChip slot="course-card" icon={null}>{text().watch}</OverviewCardOpenChip>}><span style={{display:"block",width:"100%",aspectRatio:"16 / 9",maxHeight}}><Poster entry={entry}/></span></OverviewCard></div></div>}}/></div>;
}
function Navigation({frame,navigation,onNavigate}:{frame:any;navigation:any;onNavigate:(path:string[])=>void}) {
  const branch=(entry:any,path:string[],depth:number):any=>{const next=[...path,entry.id],children=depth<3?entry[["topics","videos","chapters"][depth]]:null;return {id:"navbar:tree:"+entry.id,label:title(entry),defaultOpen:depth===0||navigation.opened_path.includes(entry.id),onClick:()=>onNavigate(next),items:children?.map((child:any)=>branch(child,next,depth+1))}};
  return <Popover open={Boolean(frame.menu_open)} onOpenChange={()=>{}}><PopoverTrigger asChild><button id="navbar:energy" className={windowChromeTitleChipClass}>{config.contract.identity.subject[config.language]}</button></PopoverTrigger><PopoverContent align="start" data-presentation-menu="navbar:tree" onOpenAutoFocus={event=>event.preventDefault()} onCloseAutoFocus={event=>event.preventDefault()}><Tree key={navigation.opened_path.join("/")} sections={[{id:"courses",items:config.contract.courses.map((course:any)=>branch(course,[],0))}]}/></PopoverContent></Popover>;
}
function Hierarchy({entries,path,frame,navigation,change,active=true}:{entries:any[];path:string[];frame:any;navigation:any;change:(value:any)=>void;active?:boolean}) {
  const depth=path.length,matches=(value:string[])=>path.every((id,index)=>value[index]===id),opened=matches(navigation.opened_path)?navigation.opened_path[depth]??null:null,revealed=matches(navigation.revealed_path)?navigation.revealed_path[depth]??null:null,interactive=active&&navigation.opened_path.length===depth;
  return entries.length?<Overview entries={entries} level={path.at(-1)??"root"} gridLabel={text()[["courses","topics","clips","chapters"][depth]]} opened={opened} revealed={revealed} pressed={revealed!==null&&navigation.pressed===true} interactive={interactive} camera={navigation.camera} onCamera={(camera:any)=>{if(interactive&&frame.cursor?.point)change({camera})}} onOpen={(id:string|null)=>change({opened_path:id?[...path,id]:path,revealed_path:[]})} onReveal={(id:string|null)=>{if(interactive)change({revealed_path:id?[...path,id]:path})}}
    renderPane={(entry:any,state:any)=>depth===3?<VideoPane entry={entry} frame={frame} onClose={()=>change({opened_path:path,revealed_path:[]})}/>:<Hierarchy entries={entry[["topics","videos","chapters"][depth]]} path={[...path,entry.id]} frame={frame} navigation={navigation} change={change} active={active&&state.opened}/>}/>:<div data-presentation-empty={path.at(-1)} className="flex h-full w-full flex-col items-center justify-center gap-double"><p>{text().empty}</p></div>;
}
function App({frame}:{frame:any}) {
  const [navigation,setNavigation]=React.useState(frame.hierarchy);
  React.useLayoutEffect(()=>setNavigation(frame.hierarchy),[frame]);
  const change=(value:any)=>setNavigation((current:any)=>({...current,...value})),navigate=(path:string[])=>change({opened_path:path,revealed_path:[]});
  const section=config.contract.identity.section[config.language],ancestors:any[]=[];
  let entries=config.contract.courses;
  for(const [depth,id] of navigation.opened_path.entries()){const entry=entries.find((value:any)=>value.id===id);if(!entry)throw Error("Unknown hierarchy path "+navigation.opened_path.join("/"));ancestors.push(entry);entries=depth<3?entry[["topics","videos","chapters"][depth]]:[]}
  return <div id="app" className="course-app" data-presentation-scene data-presentation-opened-path={JSON.stringify(navigation.opened_path)} data-presentation-revealed-path={JSON.stringify(navigation.revealed_path)} data-presentation-pressed={navigation.pressed===true?"":undefined} style={{position:"absolute",left:0,top:0,width:1600,height:900,background:"var(--base)",color:"var(--foreground)",overflow:"hidden"}}>
    <div style={{position:"absolute",left:0,top:0,width:1600}}><Navbar label="semio" showFullscreenToggle={false} items={[item(<SemioLogo className="size-medium"/>),item(<Navigation frame={frame} navigation={navigation} onNavigate={navigate}/>),navbarFillItem(),{content:label(section),centered:true}]}/></div>
    <main id="canvas" data-slot="overview-canvas" data-level="window" className="ui-surface" style={{position:"absolute",left:0,top:band().top,width:1600,height:band().height}}>
      <Hierarchy entries={config.contract.courses} path={[]} frame={frame} navigation={navigation} change={change}/>
    </main>
    <div style={{position:"absolute",left:0,top:band().footerTop,width:1600}}><Footer items={[item(<button id="footer:root" className={windowChromeTitleChipClass} onClick={()=>navigate([])}>{text().courses}</button>),...ancestors.map((entry,index)=>item(<button id={"footer:path:"+entry.id} className={windowChromeTitleChipClass} onClick={()=>navigate(navigation.opened_path.slice(0,index+1))}>{title(entry)}</button>)),navbarFillItem(),item(<button id="footer:range" className={windowChromeTitleChipClass} onClick={()=>navigate(navigation.opened_path.slice(0,-1))}>{text()[["courses","topics","clips","chapters","chapters"][navigation.opened_path.length]]}</button>)]}/></div>
    {frame.cursor?.point&&frame.cursor.visible!==false?createPortal(<img data-presentation-cursor src={config.cursors[frame.cursor.kind??"arrow"]} style={{position:"fixed",left:frame.cursor.point[0],top:frame.cursor.point[1],width:config.cursorSizes[frame.cursor.kind??"arrow"][0],height:config.cursorSizes[frame.cursor.kind??"arrow"][1],pointerEvents:"none",zIndex:2147483647}}/>,document.body):null}
  </div>;
}
(window as any).semioPresentation={
  configure(value:any){config=value;document.documentElement.lang=value.language},
  render(frame:any,reset=false){if(reset)flushSync(()=>root.render(null));flushSync(()=>root.render(<App frame={frame}/>))},
  contentCamera(value:any){
    const app=document.getElementById("app");
    if(!app)return null;
    app.style.transform="";app.style.transformOrigin="0 0";
    const progress=value?.progress??0;
    if(!document.getElementById("presentation-content-only"))document.head.append(Object.assign(document.createElement("style"),{id:"presentation-content-only",textContent:"#app[data-presentation-content-only] :is([data-window-frame-chip],[data-window-frame-border],[data-shared-border-overlay]){visibility:hidden}"}));
    app.toggleAttribute("data-presentation-content-only",progress===1);
    if(!progress){requestCameraRemeasure(document);return {progress:0,scale:1,translation:[0,0],target:null}};
    const host=[...document.querySelectorAll("[data-presentation-body]")].find(element=>element.getAttribute("data-presentation-body")===value.video_id),image=host?.querySelector("img"),box=host?.getBoundingClientRect();
    if(!box)throw Error("Content camera requires an actual video body");
    const aspect=image?.naturalWidth&&image?.naturalHeight?image.naturalWidth/image.naturalHeight:1600/900;
    const width=Math.min(box.width,box.height*aspect),height=width/aspect,target={x:box.x+(box.width-width)/2,y:box.y+(box.height-height)/2,width,height};
    const scale=1+progress*(Math.min(1600/width,900/height)-1),translation=[progress*(800-(target.x+width/2)*Math.min(1600/width,900/height)),progress*(450-(target.y+height/2)*Math.min(1600/width,900/height))];
    const grow=progress===1?Math.max((width+2)/width,(height+2)/height):1,centre=[target.x+width/2,target.y+height/2];
    app.style.transform=`matrix(${scale*grow},0,0,${scale*grow},${translation[0]+scale*centre[0]*(1-grow)},${translation[1]+scale*centre[1]*(1-grow)})`;
    requestCameraRemeasure(document);
    return {progress,scale,translation,target};
  },
  debugGeometry(){return [...document.querySelectorAll("[data-presentation-window]")].map(stack=>{const measured=measureWindowFrameMetrics(stack as HTMLElement),expected=createWindowFrameGeometry(measured);return{id:stack.id,measured,expectedBorder:expected.borderPath,actualBorders:[...stack.querySelectorAll("[data-window-frame-border] path")].filter(path=>path.getAttribute("d")).map(path=>({path:path.getAttribute("d"),state:path.getAttribute("data-shared-border-state")??path.closest("[data-window-frame-border]")?.getAttribute("data-kind")})),expectedClearances:expected.safeClearances,expectedChips:expected.chipRegions,actualState:stack.querySelector("[data-window-frame-content]")?.getAttribute("data-frame-state")}})},
  settled(){return presentationBordersSettled(document)&&[...document.querySelectorAll("[data-presentation-window]")].every(stack=>{const measured=measureWindowFrameMetrics(stack as HTMLElement);return Boolean(measured&&presentationWindowSettled(stack))})}
};
