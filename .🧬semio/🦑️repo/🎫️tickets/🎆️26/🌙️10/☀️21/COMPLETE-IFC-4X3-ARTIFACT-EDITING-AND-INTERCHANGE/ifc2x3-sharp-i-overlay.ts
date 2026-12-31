import {createHash} from "node:crypto";
/** 📐 Bounded IFC2X3-only unset-fillet I profile, built against source anchors. */
export function sharpI(source:string){
 const anchor='    if(graph.standard==="IFC2X3"&&entity.name==="IFCISHAPEPROFILEDEF"){';
 if(source.split(anchor).length!==2)throw Error("I-profile source anchor changed");
 return source.replace(anchor,`    if(graph.standard==="IFC2X3"&&entity.name==="IFCISHAPEPROFILEDEF"&&entity.args.length===8&&values.unset(entity.args[7])){
      if(values.enumeration(entity.args[0])!=="AREA"||position===undefined||this.entity(position).name!=="IFCAXIS2PLACEMENT2D")return fail("invalid-i-profile");
      const w=real(entity.args[3]),d=real(entity.args[4]),web=real(entity.args[5]),flange=real(entity.args[6]);
      if(!(w>0&&d>0&&web>0&&flange>0&&web<w&&2*flange<d))return fail("invalid-i-profile");
      const W=w/2,D=d/2,u=web/2,transform=this.axis(position),points:Point[]=[];
      for(const [x,y] of [[-W,-D],[W,-D],[W,-D+flange],[u,-D+flange],[u,D-flange],[W,D-flange],[W,D],[-W,D],[-W,D-flange],[-u,D-flange],[-u,-D+flange],[-W,-D+flange]]){
        this.tick();const point=transformPoint(transform,[x,y,0]);if(point.some(n=>!Number.isFinite(n)))fail("invalid-i-profile");points.push(point);
      }
      return points;
    }
`+anchor);
}

export function sharpIR325(source:string){const hash=(text:string)=>createHash("sha256").update(text).digest("hex");if(hash(source)!=="436fcee6d25775405d050f59f6f3ac257fb768586660b9564b5fc5782a028772")throw Error("R325 I-profile preimage changed");const result=sharpI(source);if(hash(result)!=="2e51b8bf264cf382f3464eeed0d801e9c4cd9f81a88c8009674fb99e90fee318")throw Error("I-profile postimage changed");return result}
