/** 🚲 Couple world-frame travel to measured tyre rotation in steady propulsion and a fender-braked stop. */
import {join,readFileSync,writeFileSync} from "./animal-rig";import {humans} from "./static-work-support";import vectors from "./human-wheel-travel-vectors.json";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
for(const [slug,vector] of Object.entries(vectors)){
 const file=join(humans,slug,"🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id===vector.clip);
 if(slug==="child-on-kick-scooter"){
  const phase=a.clips.find(k=>k.id==="kick-and-glide"),angle=phase.keys.at(-1).bones["wheel-rear"].angleDeg-phase.keys[0].bones["wheel-rear"].angleDeg;
  const speed=-angle*Math.PI/180*vector.radiusM/phase.durationS,brake=vector.brakeS,end=c.durationS,travel=speed*(brake+(end-brake)/2);
  const old=a.rig.root,drive="scooter-travel";a.rig.bones.find(b=>b.id===old).parent=drive;a.rig.bones.unshift({id:drive,parent:null,title:{en:"Scooter travel along the path",de:"Rollerfahrt entlang des Weges"},x:0,y:0,angleDeg:0,lengthM:0,joint:{type:"prismatic",axisDeg:0,minM:0,maxM:4}});a.rig.root=drive;
  for(const k of c.keys){const x=k.t<=brake?speed*k.t:travel,roll=-x/vector.radiusM*180/Math.PI;k.ease=k.t>=brake?"out":"linear";k.bones={...k.bones,[drive]:{dx:x},"wheel-rear":{angleDeg:roll},"wheel-front":{angleDeg:roll}};}
  c.contacts=["wheel-rear-contact","wheel-front-contact"].map(anchor=>({anchor,fromS:0,toS:end}));
  c.description={en:"The scooter rolls forward at the speed of the preceding kick cycle. The child moves the right foot onto the rear fender at 1 s and applies the brake at 2.2 s. Both tyres slow together and come to rest at 4 s.",de:"Der Roller fährt mit der Geschwindigkeit des vorangehenden Abstoßzyklus weiter. Nach 1 s setzt das Kind den rechten Fuß auf das hintere Schutzblech und bremst ab 2,2 s. Beide Räder werden langsamer und stehen nach 4 s still."};
 }else{
  const path=2*Math.PI*vector.radiusM*vector.driveTurns;
  c.advanceM=path;c.inPlaceVelocity={forwardMS:path/c.durationS,leftMS:0};
  if(slug==="cyclist"){
   const finish=structuredClone(c.keys[0]);finish.t=c.durationS;
   for(const id of ["rear-wheel","front-wheel"])finish.bones[id].angleDeg-=2880;
   for(const id of ["crank-r","crank-l"])finish.bones[id].angleDeg-=1440;
   for(const id of ["pedal-r","pedal-l"])finish.bones[id].angleDeg+=1440;
   c.keys.push(finish);
   for(const k of c.keys)k.ease="linear";
   c.description={en:"Four crank revolutions at 60 rpm drive eight wheel revolutions in the 2:1 gear. The bicycle travels 17.09 m in world space. Actor space keeps the bicycle at its placement for composition. The feet follow the cranks and the trunk rocks with the pedal stroke.",de:"Vier Kurbelumdrehungen bei 60 U/min treiben die Räder über die Übersetzung 2:1 achtmal herum. In Weltkoordinaten legt das Fahrrad 17,09 m zurück. In Figurenkoordinaten bleibt es für die Platzierung in der Szene am Ort. Die Füße folgen den Kurbeln und der Rumpf wiegt sich mit dem Tritt."};
  }else{
   c.description={en:"Three push strokes drive the chair 3.83 m along level ground. The gloved hands grip behind the top of the rim, push through 45 degrees and recover as the wheels turn. The rear wheels complete two revolutions across the loop. Actor space keeps the chair at its placement for composition.",de:"Drei Antriebsschübe bewegen den Rollstuhl auf ebenem Boden um 3,83 m. Die behandschuhten Hände greifen hinter dem Reifenscheitel, schieben durch 45 Grad und schwingen zurück, während die Räder rollen. Die Hinterräder drehen sich während eines Zyklus zweimal. In Figurenkoordinaten bleibt der Stuhl für die Platzierung in der Szene am Ort."};
  }
 }
 const e=validateAsset(a);console.log(slug,e.map(x=>[x.code,x.message.en]));if(e.length)continue;
 if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+slug);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
}
