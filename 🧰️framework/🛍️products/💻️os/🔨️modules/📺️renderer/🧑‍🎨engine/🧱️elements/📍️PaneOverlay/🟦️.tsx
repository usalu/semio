/** 📍️ Pane-local overlay anchor and shared compositor frame. */
import {useSharedBorderFrameRef} from "@semio-tech/ui-react";
import type {CSSProperties,ReactNode,RefObject} from "../⚛️react-port/🟦️.ts";

type Point=Readonly<{x:number;y:number}>;
type Placement="above"|"below"|"center"|"above-start";
/** 🧭️ Updates a live overlay without a React render when the viewport camera moves. */
export function placePaneOverlay(element:HTMLElement,point:Point|null):void{
 const visible=point!==null&&Number.isFinite(point.x)&&Number.isFinite(point.y)&&point.x>=0&&point.y>=0;
 element.style.visibility=visible?"visible":"hidden";
 if(visible){element.style.setProperty("--pane-anchor-x",point.x+"px");element.style.setProperty("--pane-anchor-y",point.y+"px");}
}
/** 🪟️ Positions interactive or passive content inside its owning pane. */
export function PaneOverlay({at,placement,width,wrap=false,passive=false,className,children,ref}:{readonly at?:Point;readonly placement:Placement;readonly width:string;readonly wrap?:boolean;readonly passive?:boolean;readonly className?:string;readonly children?:ReactNode;readonly ref?:RefObject<HTMLDivElement|null>}){
 const frame=useSharedBorderFrameRef<HTMLDivElement>();
 const transform=placement==="above"?"translate(-50%, -100%)":placement==="below"?"translate(-50%, 0)":placement==="center"?"translate(-50%, -50%)":"translate(0, -100%)";
 const style={"--pane-anchor-x":at?at.x+"px":"0px","--pane-anchor-y":at?at.y+"px":"0px",left:"var(--pane-anchor-x)",top:"var(--pane-anchor-y)",width,maxWidth:"100%",maxHeight:"100%",transform,visibility:at?"visible":"hidden"} as CSSProperties;
 return <div ref={ref} data-pane-overlay="" className={["absolute z-40",passive?"pointer-events-none":"pointer-events-auto"].join(" ")} style={style}><div ref={frame} data-level="window" data-shared-border-frame="" data-shared-border-edges="top right bottom left" data-shared-border-cells="" data-orientation="horizontal" className={["flex w-full overflow-auto bg-background text-foreground",wrap?"flex-wrap":"flex-nowrap",className].filter(Boolean).join(" ")}>{children}</div></div>;
}
