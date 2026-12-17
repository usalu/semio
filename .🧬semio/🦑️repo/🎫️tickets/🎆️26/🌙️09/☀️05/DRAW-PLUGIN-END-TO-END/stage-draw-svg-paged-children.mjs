import {readFile,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const ticket=dirname(fileURLToPath(import.meta.url)),out=join(ticket,"🗑️generated");for(const name of ["stage-svg-paged-children.mjs","stage-draw-svg-root-probe.mjs"]){const child=Bun.spawn([process.execPath,join(ticket,name)],{stdout:"inherit",stderr:"inherit"});if(await child.exited)process.exit(1);}
let source=await readFile(join(out,"live-draw-svg-root-probe.rs"),"utf8");const replace=(a,b,n=1)=>{if(source.split(a).length-1!==n)throw Error("paged Draw anchor changed: "+a);source=source.replaceAll(a,b)};
const list="semio_framework_value::PagedList<SvgNode,{usize::MAX}>";
replace("children:SvgRetireDeque<SvgNode>,style:Style,id:String,index:usize}","children:"+list+",style:Style,id:String,index:usize,reverse:usize}");
replace("children:SvgRetireDeque<SvgNode>,output:SvgRetireVec<SvgNode>}","children:"+list+",output:"+list+",reverse:usize}");
replace("IndexWork::Children {name,attrs:SvgRetireVec(attrs),children:SvgRetireDeque(children.into()),output:SvgRetireVec(Vec::new())}","IndexWork::Children {name,attrs:SvgRetireVec(attrs),children,output:semio_framework_value::PagedList::new(),reverse:0}");
replace("IndexWork::Children {name,attrs,mut children,output}=>{","IndexWork::Children {name,attrs,mut children,output,reverse}=>{");
replace("if let Some(node)=children.0.pop_front(){self.index_pending.push(IndexWork::Children {name,attrs,children,output});self.index_pending.push(IndexWork::Node(node));}","if reverse<children.len()/2 {let end=children.len()-1-reverse;children.swap(reverse,end);self.index_pending.push(IndexWork::Children {name,attrs,children,output,reverse:reverse+1});} else if let Some(node)=children.pop(){self.index_pending.push(IndexWork::Children {name,attrs,children,output,reverse});self.index_pending.push(IndexWork::Node(node));}");
replace("let placeholder=key.as_ref().map(|_|SvgNode::Element {name:name.clone(),attrs:Vec::new(),children:Vec::new()});","let placeholder=key.as_ref().map(|_|SvgNode::Element {name:name.clone(),attrs:Vec::new(),children:semio_framework_value::PagedList::new()});");
replace("let node=SvgNode::Element {name,attrs:attrs.0,children:output.0};","let node=SvgNode::Element {name,attrs:attrs.0,children:output};");
replace("Some(IndexWork::Children {output,..})=>output.0.push(node)","Some(IndexWork::Children {output,..})=>output.push(node)");
replace("Work::Children {mut children,style,id,index}=>{","Work::Children {mut children,style,id,index,reverse}=>{\n                if reverse<children.len()/2 {let end=children.len()-1-reverse;children.swap(reverse,end);self.pending.push(Work::Children {children,style,id,index,reverse:reverse+1});return Ok(());}");
replace("let Some(node)=children.0.pop_front() else", "let Some(node)=children.pop() else");
replace("self.pending.push(Work::Children {children,style,id,index:index+usize::from(element)});","self.pending.push(Work::Children {children,style,id,index:index+usize::from(element),reverse});");
replace("self.pending.push(Work::Children {children:SvgRetireDeque(children.into()),style:style.clone(),id,index:0});","self.pending.push(Work::Children {children,style:style.clone(),id,index:0,reverse:0});");
await writeFile(join(out,"paged-draw-svg-document.rs"),source);console.log("Prepared ordered paged Draw child-reader overlay; normal job work remains unfunded.");
