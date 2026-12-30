import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const file=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🟦️.ts');
export const preimage='9ac5b81aec513a1ed4989261e61da5726b44573da9bb591ef599dc1e9e7e5172';
export function source(s:string):string{
 const anchor='    if(entity.name==="IFCROUNDEDRECTANGLEPROFILEDEF")return this.roundedRectangle(entity,position);';
 const code=`    if(graph.standard==="IFC2X3"&&entity.name==="IFCISHAPEPROFILEDEF"){
      if(entity.args.length!==8||values.enumeration(entity.args[0])!=="AREA"||position===undefined||this.entity(position).name!=="IFCAXIS2PLACEMENT2D"||values.unset(entity.args[7]))return fail("invalid-i-profile");
      const w=real(entity.args[3]),d=real(entity.args[4]),web=real(entity.args[5]),flange=real(entity.args[6]),r=real(entity.args[7]);
      if(!(w>0&&d>0&&web>0&&flange>0&&r>0&&web<w&&2*flange<d&&r<(w-web)/2&&r<(d-2*flange)/2))return fail("invalid-i-profile");
      const W=w/2,D=d/2,u=web/2,points:Point[]=[],transform=this.axis(position),quarter=CURVE_SEGMENTS/4;
      const add=(x:number,y:number)=>{this.tick();const point=transformPoint(transform,[x,y,0]);if(point.some(n=>!Number.isFinite(n)))fail("invalid-i-profile");points.push(point);};
      const arc=(x:number,y:number,start:number)=>{for(let i=0;i<=quarter;i++){const angle=start-i*Math.PI/(2*quarter);add(x+r*Math.cos(angle),y+r*Math.sin(angle));}};
      add(-W,-D);add(W,-D);add(W,-D+flange);arc(u+r,-D+flange+r,-Math.PI/2);arc(u+r,D-flange-r,Math.PI);add(W,D-flange);add(W,D);add(-W,D);add(-W,D-flange);arc(-u-r,D-flange-r,Math.PI/2);arc(-u-r,-D+flange+r,0);add(-W,-D+flange);return points;
    }
`;
 if(s.split(anchor).length!==2)throw Error('wellness I-profile anchor');return s.replace(anchor,()=>code+anchor);
}
export function update():string{const text=readFileSync(file,'utf8');if(createHash('sha256').update(text).digest('hex')!==preimage)throw Error('wellness I-profile preimage');return source(text)}
export function register():void{const text=update();plugin({name:'ifc2x3-i-profile',setup(builder){builder.onLoad({filter:/ifc\/📐️geometry\/🟦️\.ts$/},()=>({contents:text,loader:'ts',resolveDir:dirname(file)}))}})}
